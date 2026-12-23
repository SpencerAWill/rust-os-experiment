//! The QEMU runner shared by `doctor`, `refs` and `spike`: the common flags, a child that is
//! always killed and reaped, the marker wait, `run_one` and the leftover sweep.

use crate::doctor::{Line, Runner, Status};
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// Flags every boot runs with.
pub(crate) const COMMON: [&str; 8] = [
    "-nographic",
    "-monitor",
    "none",
    "-no-reboot",
    "-m",
    "256M",
    "-nic",
    "none",
];

/// Kills and reaps its child when dropped, on every path including a panic.
pub(crate) struct ChildGuard(pub(crate) Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Runs `cmd` and waits for it for at most `deadline`; past it the child is killed and reaped.
pub(crate) fn run_with_deadline(
    mut cmd: Command,
    deadline: Duration,
) -> Result<ExitStatus, String> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    let mut guard = ChildGuard(
        cmd.spawn()
            .map_err(|e| format!("cannot start `{program}`: {e}"))?,
    );
    let end = Instant::now() + deadline;
    loop {
        match guard.0.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if Instant::now() >= end => {
                // The guard kills and reaps the child as it drops.
                return Err(format!(
                    "`{program}` did not finish within {} s and was killed",
                    deadline.as_secs()
                ));
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(format!("cannot wait for `{program}`: {e}")),
        }
    }
}

/// The leftover tagged QEMU processes among the pids in `pgrep -f` output: pid and program
/// basename. Each pid is checked on its own with `ps`, so a process whose arguments forge a line
/// is not believed; one that has exited (`ps` exits non-zero) is skipped, and a `ps` that cannot
/// be started is an error. `-ww` because procps-ng takes the width from an exported `COLUMNS`
/// even into a pipe.
pub(crate) fn leftovers(
    runner: &dyn Runner,
    pgrep_output: &str,
) -> Result<Vec<(u32, String)>, String> {
    let ps = |field: &str, id: &str| -> Result<Option<String>, String> {
        let c = runner.capture("ps", &["-ww", "-o", field, "-p", id])?;
        Ok(c.success.then_some(c.text))
    };
    let mut found = Vec::new();
    for pid in pgrep_output
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
    {
        let id = pid.to_string();
        let Some(comm) = ps("comm=", &id)? else {
            continue;
        };
        let Some(base) = comm.trim().rsplit('/').next().map(str::to_string) else {
            continue;
        };
        let Some(args) = ps("args=", &id)? else {
            continue;
        };
        if base.starts_with("qemu-system-")
            && (args.contains("-name xtask-doctor-") || args.contains("-name xtask-spike-"))
        {
            found.push((pid, base));
        }
    }
    Ok(found)
}

/// Kills every tagged QEMU left by an earlier run; the lines name `check`, the caller.
pub(crate) fn sweep(runner: &dyn Runner, check: &'static str) -> Vec<Line> {
    sweep_within(runner, check, Duration::from_secs(5))
}

pub(crate) fn sweep_within(runner: &dyn Runner, check: &'static str, wait: Duration) -> Vec<Line> {
    const ITEM: &str = "leftover";
    let warn = |detail: String| Line::new(Status::Warn, check, ITEM, detail);
    let found = match runner.capture("pgrep", &["-f", "xtask-(doctor|spike)-"]) {
        Ok(c) if c.success => match leftovers(runner, &c.text) {
            Ok(found) => found,
            Err(e) => return vec![warn(e)],
        },
        Ok(c) if c.code == Some(1) => return Vec::new(),
        Ok(c) => return vec![warn(format!("`pgrep` failed: {}", c.text.trim()))],
        Err(e) => return vec![warn(e)],
    };
    found
        .into_iter()
        .map(|(pid, program)| {
            let id = pid.to_string();
            match runner.capture("kill", &["-KILL", &id]) {
                Ok(c) if c.success => {}
                Ok(c) => return warn(format!("`kill` failed for pid {pid}: {}", c.text.trim())),
                Err(e) => return warn(e),
            }
            let end = Instant::now() + wait;
            loop {
                match runner.capture("kill", &["-0", &id]) {
                    Ok(c) if c.success => {}
                    Ok(_) => return warn(format!("killed pid {pid} ({program})")),
                    Err(e) => return warn(format!("cannot tell whether pid {pid} exited: {e}")),
                }
                if Instant::now() >= end {
                    return warn(format!("pid {pid} ({program}) still running"));
                }
                thread::sleep(Duration::from_millis(100));
            }
        })
        .collect()
}

/// Reads `reader` until `marker` appears or `deadline` passes, writing every byte to `log`.
/// `Ok(false)` on the deadline or on end of input without the marker.
#[cfg(test)]
pub(crate) fn wait_for_marker(
    reader: impl Read + Send + 'static,
    marker: &str,
    deadline: Duration,
    log: File,
) -> Result<bool, String> {
    wait_for_any(reader, &[marker], deadline, log).map(|f| f.is_some())
}

/// Like `wait_for_marker` for several markers: `Ok(Some(i))` for the first of `markers`
/// (lowest index when one chunk holds several) seen, `Ok(None)` on the deadline or end of input.
pub(crate) fn wait_for_any(
    reader: impl Read + Send + 'static,
    markers: &[&str],
    deadline: Duration,
    mut log: File,
) -> Result<Option<usize>, String> {
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    // The thread only forwards bytes; it ends at end of input, a read error, or when `rx` is gone.
    thread::spawn(move || {
        let mut reader = reader;
        let mut buf = [0u8; 4096];
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
    });
    let end = Instant::now() + deadline;
    let keep = markers
        .iter()
        .map(|m| m.len())
        .max()
        .unwrap_or(0)
        .saturating_sub(1);
    // The unmatched tail of earlier chunks, so a marker split across chunks is found.
    let mut window: Vec<u8> = Vec::new();
    loop {
        // `recv_timeout` returns a queued chunk before it looks at the deadline, so check it here.
        if Instant::now() >= end {
            return Ok(None);
        }
        let left = end.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(chunk) => {
                log.write_all(&chunk)
                    .map_err(|e| format!("cannot write the boot log: {e}"))?;
                window.extend_from_slice(&chunk);
                if let Some(i) = markers
                    .iter()
                    .position(|m| window.windows(m.len()).any(|w| w == m.as_bytes()))
                {
                    return Ok(Some(i));
                }
                if window.len() > keep {
                    window.drain(..window.len() - keep);
                }
            }
            Err(_) => return Ok(None),
        }
    }
}

/// Starts `program`, waits for `marker` on its stdout and stderr, and always kills and reaps it.
pub(crate) fn run_one(
    program: &str,
    args: &[String],
    marker: &str,
    deadline: Duration,
    log_path: &Path,
) -> Result<bool, String> {
    run_one_in(program, args, marker, deadline, log_path, None)
}

/// [`run_one`] for several markers; see [`wait_for_any`].
pub(crate) fn run_one_any(
    program: &str,
    args: &[String],
    markers: &[&str],
    deadline: Duration,
    log_path: &Path,
) -> Result<Option<usize>, String> {
    run_any_in(program, args, markers, deadline, log_path, None)
}

/// [`run_one`] with the child's working directory set to `cwd`, when given.
pub(crate) fn run_one_in(
    program: &str,
    args: &[String],
    marker: &str,
    deadline: Duration,
    log_path: &Path,
    cwd: Option<&Path>,
) -> Result<bool, String> {
    run_any_in(program, args, &[marker], deadline, log_path, cwd).map(|f| f.is_some())
}

/// The common body of [`run_one_in`] and [`run_one_any`]: the index of the first marker seen.
fn run_any_in(
    program: &str,
    args: &[String],
    markers: &[&str],
    deadline: Duration,
    log_path: &Path,
    cwd: Option<&Path>,
) -> Result<Option<usize>, String> {
    if let Some(dir) = log_path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let log =
        File::create(log_path).map_err(|e| format!("cannot create {}: {e}", log_path.display()))?;
    let (reader, writer) = std::io::pipe().map_err(|e| format!("cannot make a pipe: {e}"))?;
    let child = {
        // Both streams share one pipe; `cmd` is dropped at the end of this block so the only
        // write ends left are the child's, and the reader sees end of input when it exits.
        let mut cmd = Command::new(program);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(writer.try_clone().map_err(|e| e.to_string())?)
            .stderr(writer);
        if let Some(cwd) = cwd {
            cmd.current_dir(cwd);
        }
        cmd.spawn()
            .map_err(|e| format!("cannot start `{program}`: {e}"))?
    };
    let _guard = ChildGuard(child);
    wait_for_any(reader, markers, deadline, log)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::doctor::Captured;
    use std::collections::VecDeque;
    use std::path::PathBuf;

    pub(crate) fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-boot-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Yields one queued chunk per `read` call.
    struct Chunks(VecDeque<Vec<u8>>);

    impl Read for Chunks {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            match self.0.pop_front() {
                Some(c) => {
                    buf[..c.len()].copy_from_slice(&c);
                    Ok(c.len())
                }
                None => Ok(0),
            }
        }
    }

    fn chunks(parts: &[&str]) -> Chunks {
        Chunks(parts.iter().map(|p| p.as_bytes().to_vec()).collect())
    }

    fn pid_running(pid: u32) -> bool {
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .output()
            .unwrap()
            .status
            .success()
    }

    #[test]
    fn marker_found_in_a_cursor_and_the_log_holds_the_bytes() {
        let dir = temp("cursor");
        let log = dir.join("x.log");
        let found = wait_for_marker(
            std::io::Cursor::new(b"boot\nSeaBIOS (version 1)\nmore".to_vec()),
            "SeaBIOS",
            Duration::from_secs(5),
            File::create(&log).unwrap(),
        );
        assert_eq!(found, Ok(true));
        let text = std::fs::read_to_string(&log).unwrap();
        assert!(text.starts_with("boot\nSeaBIOS"), "{text:?}");
    }

    #[test]
    fn marker_split_across_two_chunks_is_found() {
        let dir = temp("split");
        let found = wait_for_marker(
            chunks(&["... UEFI Inter", "active Shell v2.2"]),
            "UEFI Interactive Shell",
            Duration::from_secs(5),
            File::create(dir.join("x.log")).unwrap(),
        );
        assert_eq!(found, Ok(true));
    }

    const CAP_MARKERS: [&str; 2] = ["cap: all checks passed", "cap: FAIL"];

    #[test]
    fn a_fail_marker_split_across_chunks_gives_its_index() {
        let dir = temp("split-fail");
        let found = wait_for_any(
            chunks(&["image at 0x80200000\ncap: FA", "IL 3\n"]),
            &CAP_MARKERS,
            Duration::from_secs(5),
            File::create(dir.join("x.log")).unwrap(),
        );
        assert_eq!(found, Ok(Some(1)));
    }

    #[test]
    fn a_pass_marker_split_across_chunks_gives_its_index() {
        let dir = temp("split-pass");
        let found = wait_for_any(
            chunks(&["cap: all che", "cks passed\n"]),
            &CAP_MARKERS,
            Duration::from_secs(5),
            File::create(dir.join("x.log")).unwrap(),
        );
        assert_eq!(found, Ok(Some(0)));
    }

    #[test]
    fn several_markers_end_in_none_at_end_of_input() {
        let dir = temp("any-eof");
        let found = wait_for_any(
            chunks(&["cap: all che", "cks"]),
            &CAP_MARKERS,
            Duration::from_secs(5),
            File::create(dir.join("x.log")).unwrap(),
        );
        assert_eq!(found, Ok(None));
    }

    #[test]
    fn eof_before_the_marker_is_false() {
        let dir = temp("eof");
        let found = wait_for_marker(
            chunks(&["nothing", "to see"]),
            "OpenSBI v",
            Duration::from_secs(5),
            File::create(dir.join("x.log")).unwrap(),
        );
        assert_eq!(found, Ok(false));
    }

    #[test]
    fn a_reader_that_never_yields_returns_false_within_the_deadline_plus_a_second() {
        let dir = temp("silent");
        let (reader, _writer_kept_open) = std::io::pipe().unwrap();
        let start = Instant::now();
        let found = wait_for_marker(
            reader,
            "never",
            Duration::from_millis(300),
            File::create(dir.join("x.log")).unwrap(),
        );
        assert_eq!(found, Ok(false));
        assert!(
            start.elapsed() < Duration::from_millis(1300),
            "{:?}",
            start.elapsed()
        );
    }

    /// Returns a full non-matching chunk on each of `0` calls, then ends: a guest that keeps
    /// printing (finite, so a broken deadline ends the test instead of filling the disk).
    struct Endless(u32);

    impl Read for Endless {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.0 == 0 {
                return Ok(0);
            }
            self.0 -= 1;
            buf.fill(b'x');
            Ok(buf.len())
        }
    }

    #[test]
    fn a_reader_that_never_stops_printing_returns_false_within_the_deadline_plus_a_second() {
        let dir = temp("endless");
        // A long marker that almost matches makes each queued chunk slow to scan, so the
        // queue is never empty and `recv_timeout` never reports the deadline by itself.
        let marker = format!("{}y", "x".repeat(4000));
        let start = Instant::now();
        let found = wait_for_marker(
            Endless(8000),
            &marker,
            Duration::from_millis(100),
            File::create(dir.join("x.log")).unwrap(),
        );
        assert_eq!(found, Ok(false));
        assert!(
            start.elapsed() < Duration::from_millis(1100),
            "{:?}",
            start.elapsed()
        );
    }

    #[test]
    fn a_child_guard_dropped_in_a_panic_leaves_the_child_reaped() {
        let child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .unwrap();
        let pid = child.id();
        assert!(pid_running(pid));
        let result = std::panic::catch_unwind(move || {
            let _guard = ChildGuard(child);
            panic!("doctor panicked");
        });
        assert!(result.is_err());
        assert!(!pid_running(pid), "child {pid} still running");
    }

    #[test]
    fn run_one_finds_the_marker_on_stderr_and_kills_the_child() {
        let dir = temp("run-found");
        let log = dir.join("sub/x.log");
        let start = Instant::now();
        let found = run_one(
            "sh",
            &["-c".into(), "echo out; echo MARK >&2; exec sleep 30".into()],
            "MARK",
            Duration::from_secs(10),
            &log,
        );
        assert_eq!(found, Ok(true));
        assert!(start.elapsed() < Duration::from_secs(5));
        let text = std::fs::read_to_string(&log).unwrap();
        assert!(text.contains("out") && text.contains("MARK"), "{text:?}");
    }

    #[test]
    fn run_one_times_out_and_still_returns() {
        let dir = temp("run-timeout");
        let start = Instant::now();
        let found = run_one(
            "sleep",
            &["30".into()],
            "MARK",
            Duration::from_millis(300),
            &dir.join("x.log"),
        );
        assert_eq!(found, Ok(false));
        assert!(start.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn run_one_reports_a_program_that_cannot_start() {
        let dir = temp("run-missing");
        let r = run_one(
            "no-such-program-xtask",
            &[],
            "MARK",
            Duration::from_secs(1),
            &dir.join("x.log"),
        );
        assert!(r.is_err());
    }

    /// Replies to `pgrep` with a canned result, to `kill -KILL` with success, and to `kill -0`
    /// with failure (the process is gone); records every call.
    pub(crate) struct Pgrep(pub(crate) Captured);

    pub(crate) fn none() -> Captured {
        Captured {
            success: false,
            code: Some(1),
            text: String::new(),
        }
    }

    pub(crate) fn reply(success: bool, code: i32, text: &str) -> Captured {
        Captured {
            success,
            code: Some(code),
            text: text.to_string(),
        }
    }

    impl Runner for Pgrep {
        fn capture(&self, program: &str, args: &[&str]) -> Result<Captured, String> {
            match (program, args) {
                ("pgrep", _) => Ok(self.0.clone()),
                ("kill", ["-KILL", _]) => Ok(reply(true, 0, "")),
                ("kill", ["-0", _]) => Ok(reply(false, 1, "No such process")),
                _ => Err(format!("unexpected {program} {args:?}")),
            }
        }
    }

    /// A fake keyed on program and arguments: `pgrep`, `ps -ww -o comm= -p <pid>`,
    /// `ps -ww -o args= -p <pid>`, `kill -KILL` and `kill -0`; records the calls. A pid missing from
    /// `procs` is gone (`ps` exits 1).
    pub(crate) struct Recording {
        pgrep: Result<Captured, String>,
        /// `(pid, comm, args)` of each live process.
        procs: Vec<(u32, &'static str, &'static str)>,
        alive: bool,
        kill0_cannot_start: bool,
        ps_cannot_start: bool,
        kill_exit: i32,
        eol: &'static str,
        calls: std::cell::RefCell<Vec<String>>,
    }

    impl Runner for Recording {
        fn capture(&self, program: &str, args: &[&str]) -> Result<Captured, String> {
            self.calls
                .borrow_mut()
                .push(format!("{program} {}", args.join(" ")));
            match (program, args) {
                ("pgrep", _) => self.pgrep.clone(),
                ("ps", _) if self.ps_cannot_start => Err("cannot start `ps`: nope".into()),
                ("ps", ["-ww", "-o", field @ ("comm=" | "args="), "-p", pid]) => {
                    let pid: u32 = pid.parse().unwrap();
                    Ok(match self.procs.iter().find(|p| p.0 == pid) {
                        Some(p) => {
                            let text = if *field == "comm=" { p.1 } else { p.2 };
                            reply(true, 0, &format!("{text}{}", self.eol))
                        }
                        None => reply(false, 1, ""),
                    })
                }
                ("kill", ["-KILL", _]) if self.kill_exit != 0 => {
                    Ok(reply(false, self.kill_exit, "Operation not permitted"))
                }
                ("kill", ["-KILL", _]) => Ok(reply(true, 0, "")),
                ("kill", ["-0", _]) if self.kill0_cannot_start => {
                    Err("cannot start `kill`: boom".into())
                }
                ("kill", ["-0", _]) if self.alive => Ok(reply(true, 0, "")),
                ("kill", ["-0", _]) => Ok(reply(false, 1, "No such process")),
                _ => Err(format!("unexpected {program} {args:?}")),
            }
        }
    }

    const PROCS: [(u32, &str, &str); 7] = [
        (
            101,
            "qemu-system-riscv64",
            "qemu-system-riscv64 -M virt -name xtask-doctor-leftover",
        ),
        (
            202,
            "/opt/homebrew/bin/qemu-system-riscv64",
            "/opt/homebrew/bin/qemu-system-riscv64 -nographic -name xtask-doctor-riscv64-uefi",
        ),
        (303, "qemu-system-x86_64", "qemu-system-x86_64 -M q35"),
        // A forged process: its arguments carry the tag and a newline then another pid.
        (
            404,
            "sh",
            "sh -c echo\n505 qemu-system-riscv64 -name xtask-doctor-x",
        ),
        // Tagged, but not a QEMU binary.
        (606, "vim", "vim -name xtask-doctor-notes"),
        // The pid the forged line names, alive and not QEMU.
        (505, "bash", "bash"),
        // Linux truncates `comm` to 15 characters.
        (
            808,
            "qemu-system-ris",
            "qemu-system-riscv64 -M virt -name xtask-doctor-x",
        ),
    ];

    pub(crate) fn recording(pgrep: Result<Captured, String>, alive: bool) -> Recording {
        Recording {
            pgrep,
            procs: PROCS.to_vec(),
            alive,
            kill0_cannot_start: false,
            ps_cannot_start: false,
            kill_exit: 0,
            eol: "\n",
            calls: std::cell::RefCell::default(),
        }
    }

    /// What `pgrep -f 'xtask-(doctor|spike)-'` prints for [`PROCS`], plus 505 (named by the forged line,
    /// alive as `bash`), 707 (gone) and 808 (a 15-character `comm`).
    pub(crate) const PGREP: &str = "101\n202\n303\n404\n505\n606\n707\n808\n";

    #[test]
    fn sweep_prints_nothing_when_pgrep_exits_1() {
        let r = recording(Ok(none()), false);
        assert_eq!(sweep(&r, "smoke-boot"), vec![]);
        assert_eq!(*r.calls.borrow(), ["pgrep -f xtask-(doctor|spike)-"]);
    }

    #[test]
    fn sweep_warns_once_when_pgrep_exits_2_or_cannot_start() {
        let r = recording(Ok(reply(false, 2, "pgrep: bad")), false);
        let lines = sweep(&r, "smoke-boot");
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert_eq!(lines[0].status, Status::Warn);
        assert!(
            lines[0]
                .to_string()
                .starts_with("warn smoke-boot leftover:")
        );
        assert!(!r.calls.borrow().iter().any(|c| c.starts_with("kill")));
        let cannot = recording(Err("cannot start `pgrep`".into()), false);
        assert_eq!(sweep(&cannot, "smoke-boot").len(), 1);
    }

    #[test]
    fn sweep_kills_only_tagged_qemu_processes_also_with_a_full_path_and_crlf() {
        for eol in ["\n", "\r\n"] {
            let mut r = recording(Ok(reply(true, 0, &PGREP.replace('\n', eol))), false);
            r.eol = eol;
            let text: Vec<String> = sweep(&r, "smoke-boot")
                .iter()
                .map(ToString::to_string)
                .collect();
            assert_eq!(
                text,
                [
                    "warn smoke-boot leftover: killed pid 101 (qemu-system-riscv64)",
                    "warn smoke-boot leftover: killed pid 202 (qemu-system-riscv64)",
                    "warn smoke-boot leftover: killed pid 808 (qemu-system-ris)",
                ],
                "{eol:?}"
            );
            let calls = r.calls.borrow();
            let kills: Vec<&String> = calls
                .iter()
                .filter(|c| c.starts_with("kill -KILL"))
                .collect();
            assert_eq!(
                kills,
                ["kill -KILL 101", "kill -KILL 202", "kill -KILL 808"],
                "{eol:?}"
            );
            assert_eq!(calls[0], "pgrep -f xtask-(doctor|spike)-");
            // The forged line's named victim is alive and is not QEMU: never killed.
            assert!(!calls.iter().any(|c| c == "kill -KILL 505"), "{eol:?}");
            assert!(calls.iter().any(|c| c == "ps -ww -o args= -p 101"));
        }
    }

    #[test]
    fn sweep_warns_when_kill_0_cannot_start_instead_of_saying_killed() {
        let mut r = recording(Ok(reply(true, 0, "101\n")), false);
        r.kill0_cannot_start = true;
        let lines = sweep(&r, "smoke-boot");
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert_eq!(lines[0].status, Status::Warn);
        assert!(lines[0].detail.contains("boom"), "{}", lines[0]);
        assert!(!lines[0].detail.contains("killed"), "{}", lines[0]);
    }

    #[test]
    fn sweep_warns_once_when_ps_cannot_start() {
        let mut r = recording(Ok(reply(true, 0, "101\n202\n")), false);
        r.ps_cannot_start = true;
        let lines = sweep(&r, "smoke-boot");
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0]
                .to_string()
                .starts_with("warn smoke-boot leftover:"),
            "{}",
            lines[0]
        );
        assert!(lines[0].detail.contains("nope"), "{}", lines[0]);
        assert!(!r.calls.borrow().iter().any(|c| c.starts_with("kill")));
    }

    #[test]
    fn sweep_warns_once_when_kill_fails_and_does_not_wait() {
        let mut r = recording(Ok(reply(true, 0, "101\n")), true);
        r.kill_exit = 1;
        let lines = sweep_within(&r, "smoke-boot", Duration::from_secs(30));
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].detail.contains("`kill` failed"), "{}", lines[0]);
        assert!(lines[0].detail.contains("101"), "{}", lines[0]);
        assert!(!r.calls.borrow().iter().any(|c| c == "kill -0 101"));
    }

    #[test]
    fn sweep_says_so_when_a_leftover_survives_the_wait() {
        let r = recording(Ok(reply(true, 0, PGREP)), true);
        let lines = sweep_within(&r, "smoke-boot", Duration::from_millis(250));
        assert_eq!(lines.len(), 3);
        assert_eq!(
            lines[0].to_string(),
            "warn smoke-boot leftover: pid 101 (qemu-system-riscv64) still running"
        );
    }

    #[test]
    fn a_child_past_its_deadline_is_killed_and_reaped() {
        // The pid is not returned, so the child records its own (kept by `exec`).
        let dir = temp("deadline-pid");
        let pidfile = dir.join("pid");
        let mut unique = Command::new("sh");
        unique.args([
            "-c",
            &format!("echo $$ > '{}'; exec sleep 30", pidfile.display()),
        ]);
        let start = Instant::now();
        let r = run_with_deadline(unique, Duration::from_secs(1));
        assert!(r.is_err(), "{r:?}");
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "{:?}",
            start.elapsed()
        );
        let pid: u32 = std::fs::read_to_string(&pidfile)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(!pid_running(pid), "sleep {pid} still running");
        // A child that finishes in time returns its status.
        let mut quick = Command::new("sh");
        quick.args(["-c", "exit 3"]);
        let status = run_with_deadline(quick, Duration::from_secs(5)).unwrap();
        assert_eq!(status.code(), Some(3));
    }

    #[test]
    fn sweep_kills_a_leftover_tagged_xtask_spike() {
        let mut r = recording(Ok(reply(true, 0, "909\n")), false);
        r.procs.push((
            909,
            "qemu-system-aarch64",
            "qemu-system-aarch64 -M virt -name xtask-spike-entry-state-aarch64-tcg",
        ));
        let text: Vec<String> = sweep(&r, "spike").iter().map(ToString::to_string).collect();
        assert_eq!(
            text,
            ["warn spike leftover: killed pid 909 (qemu-system-aarch64)"]
        );
        assert!(r.calls.borrow().iter().any(|c| c == "kill -KILL 909"));
    }

    #[test]
    fn sweep_leaves_xtask_spikes_alone() {
        let mut r = recording(Ok(reply(true, 0, "910\n911\n")), false);
        // Tagged `xtask-spike-`, but not a QEMU binary.
        r.procs.push((911, "vim", "vim -name xtask-spike-notes"));
        r.procs.push((
            910,
            "qemu-system-aarch64",
            "qemu-system-aarch64 -M virt -name xtask-spikes-x",
        ));
        assert_eq!(sweep(&r, "spike"), vec![]);
        assert!(!r.calls.borrow().iter().any(|c| c.starts_with("kill")));
    }
}
