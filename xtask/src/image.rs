//! `cargo xtask build --arch <a> [--release]` and `cargo xtask run --arch <a> [--release]
//! [--panic|--fault|--paging|--entry|--hext [--no-h]|--repeat <N>]`: build the kernel image (dev
//! profile, or release with `--release`) and boot it under QEMU.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::doctor::{SystemRunner, find_firmware};
use crate::metrics::repository_root;
// The pinned archive's name and digest only: this file never calls the download (a guard test
// in `main.rs` allows exactly this one line).
use crate::limine::{ARCHIVE, LIMINE_SHA256};
use crate::qemu::{COMMON, run_one_any};
use crate::spike::compile::{elf_from_messages, is_removed};
use crate::targets::{Arch, Boot, Paging, RunFacts, UserEvidence};

/// What a `run` expects of the boot (spec 032 section 4.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// The capability demo must pass.
    Normal,
    /// The image panics on purpose (`BOOT_SCENARIO=panic`).
    Panic,
    /// The image faults on purpose (`BOOT_SCENARIO=fault`) and the trap report must match.
    Fault,
    /// The image checks its page tables and maps a user page (`BOOT_SCENARIO=paging`, every
    /// architecture; spec 033 section 4.7, spec 049 section 4.7, spec 050 section 4.8).
    Paging,
    /// The image enters user mode, makes two calls and judges the answers (`BOOT_SCENARIO=entry`,
    /// `x86_64`, `aarch64` and `riscv64`; spec 036 R8). On all three the run ends in the user
    /// program's fault report (spec 038 section 4.6, spec 049 section 4.6, spec 050 section 4.6).
    Entry,
    /// The image reads `hstatus` and `hgatp` in S-mode and reports (`BOOT_SCENARIO=hext`, `riscv64`;
    /// spec 044 section 4.5). With `no_h` the core has no H extension (`-cpu rv64,h=off`) and the run
    /// must end in an illegal-instruction trap.
    Hext {
        /// Whether the H extension is turned off.
        no_h: bool,
    },
}

impl Mode {
    /// The `BOOT_SCENARIO` name of this mode: the one copy of the table, kept equal to
    /// `kernel::boot_scenario::NAMES` by a test that reads that file (spec 045 section 4.4).
    pub(crate) fn scenario_name(self) -> &'static str {
        match self {
            Mode::Normal => "normal",
            Mode::Panic => "panic",
            Mode::Fault => "fault",
            Mode::Paging => "paging",
            Mode::Entry => "entry",
            Mode::Hext { .. } => "hext",
        }
    }
}

/// Fails for an architecture with no row in the table: `Ok` exactly when the table has run facts for `arch`.
pub(crate) fn check_runnable(arch: Arch) -> Result<(), String> {
    facts(arch).map(drop)
}

/// A hex hash of the link script's bytes. Cargo does not track the script, so the hash goes into
/// `-C metadata`: it changes the fingerprint exactly when the script's content changes.
pub(crate) fn script_hash(bytes: &[u8]) -> String {
    use std::hash::{DefaultHasher, Hasher};
    let mut hasher = DefaultHasher::new();
    hasher.write(bytes);
    format!("{:016x}", hasher.finish())
}

/// The path of the link script for `arch`.
fn script_path(root: &Path, arch: Arch) -> PathBuf {
    root.join("crates")
        .join("kernel-image")
        .join("link")
        .join(format!("{}.ld", arch.name()))
}

/// The arguments of the `cargo` run that builds the image (spec 020 section 4.2); `hash` is the
/// [`script_hash`] of the link script, and `release` picks cargo's release profile.
pub(crate) fn build_args(
    root: &Path,
    arch: Arch,
    mode: Mode,
    hash: &str,
    release: bool,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = [
        "rustc",
        "--locked",
        "-p",
        "kernel-image",
        "--target",
        arch.triple(),
        "--message-format=json-render-diagnostics",
    ]
    .map(OsString::from)
    .to_vec();
    if release {
        args.push("--release".into());
    }
    let mut link = OsString::from("link-arg=-T");
    link.push(script_path(root, arch));
    args.extend(["--", "-C"].map(OsString::from));
    args.push(link);
    if arch == Arch::X86_64 {
        // rustc's `x86_64-unknown-none` is a static PIE by default; Limine could slide it, so the
        // printed address would not be the link address (spec 022 section 4.2).
        args.extend(["-C", "relocation-model=static"].map(OsString::from));
    }
    args.push("-C".into());
    args.push(format!("metadata={hash}-{}", mode.scenario_name()).into());
    args
}

/// The child's environment: `parent` without the variables that would pin a toolchain or replace
/// the link argument, and with `RUSTUP_AUTO_INSTALL=0` (lesson xtask-9). A `BOOT_SCENARIO` of the
/// parent is dropped; `mode`'s own is added, except for `Normal`, which leaves it unset. Every
/// `CARGO_PROFILE_*` variable is dropped too, so the caller's shell cannot change the image's
/// overflow checks or optimization (spec 047 section 4.1).
pub(crate) fn build_env(parent: &[(OsString, OsString)], mode: Mode) -> Vec<(OsString, OsString)> {
    let mut env: Vec<_> = parent
        .iter()
        .filter(|(key, _)| {
            let key = key.to_string_lossy();
            !is_removed(&key)
                && !key.starts_with("CARGO_PROFILE_")
                && key != "RUSTUP_AUTO_INSTALL"
                && key != "BOOT_SCENARIO"
        })
        .cloned()
        .collect();
    env.push(("RUSTUP_AUTO_INSTALL".into(), "0".into()));
    if mode != Mode::Normal {
        env.push(("BOOT_SCENARIO".into(), mode.scenario_name().into()));
    }
    env
}

/// `text` with control characters escaped, except newline and tab (lesson xtask-10).
pub(crate) fn escape_control(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if c.is_control() && c != '\n' && c != '\t' {
                c.escape_debug().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

/// The most boots one `run --repeat` may ask for.
const MAX_REPEAT: u32 = 100;

/// `cargo xtask build --arch <arch> [--release]`.
pub(crate) fn build(arch: Arch, release: bool) -> Result<(), String> {
    build_elf(arch, Mode::Normal, release).map(drop)
}

/// Compiles the image, prints the path of the ELF and returns it (for `run`).
pub(crate) fn build_elf(arch: Arch, mode: Mode, release: bool) -> Result<PathBuf, String> {
    check_runnable(arch)?;
    let root = repository_root()?;
    let parent: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let script = script_path(&root, arch);
    let bytes = std::fs::read(&script)
        .map_err(|e| format!("cannot read the link script {}: {e}", script.display()))?;
    let output = Command::new("cargo")
        .current_dir(&root)
        .args(build_args(&root, arch, mode, &script_hash(&bytes), release))
        .env_clear()
        .envs(build_env(&parent, mode))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("failed to start `cargo rustc`: {e}"))?;
    eprint!(
        "{}",
        escape_control(&String::from_utf8_lossy(&output.stderr))
    );
    if !output.status.success() {
        return Err(format!(
            "the build of kernel-image failed ({})",
            output.status
        ));
    }
    // The path comes from cargo, not from a guess: a `build.target-dir` in a cargo config moves it.
    let elf = elf_from_messages(&String::from_utf8_lossy(&output.stdout))?;
    println!("{}", elf.display());
    Ok(elf)
}

/// How long a boot may take before it counts as failed (spec 020 section 4.5).
const DEADLINE: Duration = Duration::from_secs(20);

/// The run facts of `arch` from the table, or the reason it has none.
fn facts(arch: Arch) -> Result<RunFacts, String> {
    arch.run_facts()
        .ok_or_else(|| format!("no run facts for {}", arch.name()))
}

/// The firmware file `LimineUefi` boots from, found by `doctor`'s search.
const UEFI_FIRMWARE: &str = "edk2-x86_64-code.fd";

/// The two host paths a `LimineUefi` boot hands to QEMU; the `Kernel` rows ignore them.
#[derive(Debug, Clone, Copy)]
struct Uefi<'a> {
    /// The EDK2 code file, attached read-only as pflash.
    firmware: &'a Path,
    /// The staged volume directory, attached as a read-only `fat:` drive.
    volume: &'a Path,
}

/// `path` as it may appear in a QEMU `-drive` value, or the reason it may not: QEMU splits the
/// value on `,` (a doubled `,,` would escape it) and `fat:` ends at `:`, so a path with either is
/// refused rather than escaped.
fn drive_path<'a>(path: &'a Path, what: &str) -> Result<&'a str, String> {
    path.to_str()
        .filter(|text| !text.contains([',', ':']))
        .ok_or_else(|| {
            format!(
                "the {what} path {} is not UTF-8 or has a `,` or `:`, which QEMU's `-drive` \
                 syntax cannot carry; run from a path without them",
                escape_control(&format!("{:?}", path.to_string_lossy()))
            )
        })
}

/// The QEMU arguments: `COMMON`, then the machine arguments of `arch` and what it boots. Nothing
/// else is passed (spec 020 section 4.5, amended for `LimineUefi` by spec 022 section 4.1). A
/// `LimineUefi` path QEMU's `-drive` syntax cannot carry is an error.
fn qemu_args(facts: &RunFacts, elf: &Path, uefi: &Uefi<'_>) -> Result<Vec<String>, String> {
    let mut args: Vec<String> = COMMON.iter().map(ToString::to_string).collect();
    args.extend(facts.machine_args.iter().map(ToString::to_string));
    match facts.boot {
        Boot::Kernel => args.extend(["-kernel".to_string(), elf.display().to_string()]),
        Boot::LimineUefi => {
            let firmware = drive_path(uefi.firmware, "firmware")?;
            let volume = drive_path(uefi.volume, "volume")?;
            args.extend([
                "-drive".to_string(),
                format!("if=pflash,format=raw,unit=0,readonly=on,file={firmware}"),
                "-drive".to_string(),
                format!("format=raw,if=virtio,readonly=on,file=fat:{volume}"),
            ]);
        }
    }
    Ok(args)
}

/// The `limine.conf` of the staged volume (spec 022 section 4.3): no menu delay, one entry that
/// loads `/kernel` from the boot volume with the Limine protocol.
const LIMINE_CONF: &str = "timeout: 0\n\n/kernel\n    protocol: limine\n    path: boot():/kernel\n";

/// The directory `run` stages the volume in.
fn volume_dir(root: &Path, arch: Arch) -> PathBuf {
    root.join("target")
        .join("run")
        .join(format!("{}-esp", arch.name()))
}

/// Where `fetch-limine` leaves the pinned Limine binary.
fn limine_binary(root: &Path) -> PathBuf {
    root.join("target").join("limine").join("BOOTX64.EFI")
}

/// The pinned Limine binary, or the instruction to fetch it (`run` never uses the network). The
/// archive `fetch-limine` verified must be beside it and still have the pinned digest.
fn require_limine(root: &Path) -> Result<PathBuf, String> {
    require_limine_pinned(root, LIMINE_SHA256)
}

/// `require_limine` against an explicit digest, so a test can use an archive of its own.
fn require_limine_pinned(root: &Path, sha256: &str) -> Result<PathBuf, String> {
    let path = limine_binary(root);
    let archive = path.with_file_name(ARCHIVE);
    let hint = "run `! cargo xtask fetch-limine` (it needs the network, so it runs outside the \
                sandbox)";
    let shown = |p: &Path| escape_control(&p.display().to_string());
    if !path.is_file() {
        return Err(format!("{} is missing; {hint}", shown(&path)));
    }
    match crate::refs::digest_of(&archive) {
        Ok(d) if d == sha256 => Ok(path),
        Ok(d) => Err(format!(
            "{} has digest {d}, not the pinned {}; {hint}",
            shown(&archive),
            sha256
        )),
        Err(_) => Err(format!(
            "{} is missing or unreadable; {hint}",
            shown(&archive)
        )),
    }
}

/// Deletes and recreates `dir` and fills it with exactly `EFI/BOOT/BOOTX64.EFI` (a copy of
/// `limine_efi`), `EFI/BOOT/limine.conf` and `kernel` (a copy of `elf`); nothing else survives
/// (spec 022 section 4.1).
fn stage_volume(dir: &Path, limine_efi: &Path, elf: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("cannot clear {}: {e}", dir.display())),
    }
    let boot = dir.join("EFI").join("BOOT");
    std::fs::create_dir_all(&boot).map_err(|e| format!("cannot create {}: {e}", boot.display()))?;
    let copy = |from: &Path, to: PathBuf| {
        std::fs::copy(from, &to)
            .map(drop)
            .map_err(|e| format!("cannot copy {} to {}: {e}", from.display(), to.display()))
    };
    copy(limine_efi, boot.join("BOOTX64.EFI"))?;
    copy(elf, dir.join("kernel"))?;
    let conf = boot.join("limine.conf");
    std::fs::write(&conf, LIMINE_CONF).map_err(|e| format!("cannot write {}: {e}", conf.display()))
}

/// What the serial output must contain for the boot to count.
fn marker(facts: &RunFacts, panic: bool) -> String {
    if panic {
        ": deliberate".to_string()
    } else {
        // The banner prints `{image_start:#010x}` (crates/kernel/src/report.rs): `0x` and at
        // least eight digits, more when the value needs them. The same format is used here.
        format!("image at {:#010x}", facts.load_address)
    }
}

/// True only if `log` has `panicked at crates/kernel-image/src/<name>.rs:<digits>:` (the panic
/// report's location, spec 020 R6).
fn panic_location_ok(log: &str) -> bool {
    const PREFIX: &str = "panicked at crates/kernel-image/src/";
    log.match_indices(PREFIX).any(|(at, _)| {
        let rest = &log[at + PREFIX.len()..];
        let Some(rs) = rest.find(".rs:") else {
            return false;
        };
        let name = &rest[..rs];
        if name.is_empty() || name.contains(|c: char| c.is_whitespace() || c == ':') {
            return false;
        }
        let after = &rest[rs + ".rs:".len()..];
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        digits > 0 && after[digits..].starts_with(':')
    })
}

/// The last 10 lines of `log`, control characters escaped (lesson xtask-10).
fn log_tail(log: &str) -> String {
    let lines: Vec<&str> = log.lines().collect();
    escape_control(&lines[lines.len().saturating_sub(10)..].join("\n"))
}

/// With `panic`, the marker alone is not enough: the location must have been printed too.
fn location_outcome(panic: bool, log: &str) -> Result<(), String> {
    if panic && !panic_location_ok(log) {
        return Err(format!(
            "the panic marker appeared without a `crates/kernel-image/src/<file>.rs:<line>:` \
             location; last lines of the log:\n{}",
            log_tail(log)
        ));
    }
    Ok(())
}

/// Where the serial output of a run is written.
fn log_path(root: &Path, arch: Arch) -> PathBuf {
    root.join("target")
        .join("run")
        .join(format!("{}.log", arch.name()))
}

/// The QEMU arguments a mode adds after the machine's: `-cpu rv64,h=off` for `--hext --no-h`.
fn mode_args(mode: Mode) -> &'static [&'static str] {
    match mode {
        Mode::Hext { no_h: true } => &["-cpu", "rv64,h=off"],
        _ => &[],
    }
}

/// What `run` waits for. `Normal`: `cap: all checks passed` (index 0), `cap: FAIL` (1) and
/// the whole lines `trap: stopped` (2) and `trap: nested` (3): an unexpected exception, waited for
/// to its last line so the log holds the whole report. `Panic`: the panic marker and the same two
/// trap lines (1, 2). `Fault`: `trap: stopped` (0), `cap: FAIL` (1) and `trap: nested` (2); the pass line
/// is not waited for, the report comes after it. `Hext { no_h: false }`: `hext: present` (0), then
/// `cap: FAIL` (1), `trap: nested` (2) and `trap: stopped` (3). `Hext { no_h: true }`: `trap: stopped`
/// (0), `cap: FAIL` (1), `trap: nested` (2) and `hext: present` (3), which is a failure there.
///
/// aarch64 and riscv64 build their final tables in every mode, so there every mode but `Paging`
/// (which has it at index 1) also waits for `mm: stopped`, after the mode's own markers; [`judge`] fails on it.
fn wait_markers(facts: &RunFacts, mode: Mode) -> Vec<String> {
    let mut markers = mode_markers(facts, mode);
    if matches!(facts.paging, Paging::Aarch64 | Paging::Riscv64) && mode != Mode::Paging {
        markers.push(PAGING_STOPPED.to_string());
    }
    markers
}

/// The markers of `mode` itself, as [`wait_markers`] lists them.
fn mode_markers(facts: &RunFacts, mode: Mode) -> Vec<String> {
    match mode {
        Mode::Panic => vec![
            marker(facts, true),
            TRAP_STOPPED.to_string(),
            TRAP_NESTED.to_string(),
        ],
        // The pass line is printed by `boot_demo` (crates/kernel/src/cap/demo.rs); the test
        // `pass_line_matches_the_demo` keeps the two equal.
        Mode::Normal => vec![
            "cap: all checks passed".to_string(),
            "cap: FAIL".to_string(),
            TRAP_STOPPED.to_string(),
            TRAP_NESTED.to_string(),
        ],
        Mode::Paging => vec![
            format!("{PAGING_PASS}\n"),
            PAGING_STOPPED.to_string(),
            TRAP_STOPPED.to_string(),
            TRAP_NESTED.to_string(),
        ],
        // `entry: stopped` is the last line of both a pass and an `entry: FAIL` (xtask-14); the
        // two trap lines are those of `Paging`.
        Mode::Entry if facts.entry_ends_in_fault.is_some() => vec![
            // The run ends in the user program's fault report, so the
            // pass is the report's last line (0); `entry: stopped` is a failure (1).
            TRAP_STOPPED.to_string(),
            format!("{ENTRY_STOPPED}\n"),
            TRAP_NESTED.to_string(),
        ],
        Mode::Entry => vec![
            format!("{ENTRY_STOPPED}\n"),
            TRAP_STOPPED.to_string(),
            TRAP_NESTED.to_string(),
        ],
        Mode::Fault => vec![
            "trap: stopped".to_string(),
            "cap: FAIL".to_string(),
            "trap: nested".to_string(),
        ],
        // The positive run ends on `hext: present` (0); a trap in it is a failure. The negative
        // run ends on the trap report (0); `hext: present` in it is a failure.
        Mode::Hext { no_h: false } => vec![
            HEXT_PRESENT.to_string(),
            "cap: FAIL".to_string(),
            TRAP_NESTED.to_string(),
            TRAP_STOPPED.to_string(),
        ],
        Mode::Hext { no_h: true } => vec![
            TRAP_STOPPED.to_string(),
            "cap: FAIL".to_string(),
            TRAP_NESTED.to_string(),
            HEXT_PRESENT.to_string(),
        ],
    }
}

/// The last line of a fault report, with its newline; matching it whole (no leading newline, so a
/// report that is the first output matches too) keeps QEMU running until the report is complete.
const TRAP_STOPPED: &str = "trap: stopped\n";
/// The last line of a positive `--hext` report, with its newline.
const HEXT_PRESENT: &str = "hext: present\n";
/// The start of the probe line, `hext: probe at 0x<addr>`.
const HEXT_PROBE_HEAD: &str = "hext: probe at ";
/// The start of the `hstatus` line, `hext: hstatus=0x<hex>`.
const HEXT_HSTATUS_HEAD: &str = "hext: hstatus=0x";
/// The start of the `hgatp` line, `hext: hgatp sv39x4=<yes|no> ...`.
const HEXT_HGATP_HEAD: &str = "hext: hgatp ";
/// The nested-trap line: an unexpected exception whose report itself trapped.
const TRAP_NESTED: &str = "trap: nested\n";

/// The lines of a `--paging` run (spec 033 section 4.7), printed by the `paging` scenario's
/// sequence in `crates/kernel-image/src/boot/paging_checks.rs`; `{:#018x}` is the width of every address and value.
///
/// ```text
/// mm: tables switched cr3=0x<phys>
/// mm: user page 0x<virt> -> 0x<phys> read back 0x<value>
/// mm: refused 0x<virt> UpperHalf
/// mm: all checks passed
/// ```
const PAGING_SWITCHED: &str = "mm: tables switched";
/// Start of the user-page line; ` -> ` and ` read back ` follow.
const PAGING_USER: &str = "mm: user page ";
/// The text between the physical address and the value on the user-page line.
const PAGING_READ_BACK: &str = " read back ";
/// Start of the refusal line; the error name ends it.
const PAGING_REFUSED: &str = "mm: refused ";
/// The refusal's error name: a user page over a kernel address.
const PAGING_REFUSED_ERROR: &str = " UpperHalf";
/// The aarch64-only parts (spec 049 section 3): the arena line and its frame count.
const PAGING_ARENA: &str = "mm: arena phys=";
const PAGING_FRAMES: &str = " frames=";
/// The image's arena has 256 frames, of which the last is the data frame.
const PAGING_ARENA_FRAMES: u32 = 255;
/// Start of the direct-map line; [`PAGING_READ_BACK`] and the value follow.
const PAGING_DIRECT: &str = "mm: direct map ";
/// Start and end of the guard-page line.
const PAGING_GUARD: &str = "mm: guard page ";
const PAGING_UNMAPPED: &str = " unmapped";
/// The other refusals' ends; [`PAGING_IMAGE_FRAME`] is followed by `<bool> x=<bool>`.
const PAGING_TABLE_FRAME: &str = " TableFrame";
const PAGING_NOT_USER: &str = " NotUser";
const PAGING_IMAGE_FRAME: &str = " ImageFrame user=true w=";
/// The refusal of the UART page: `kernel::mem::layout::UART_PHYS` (a test reads that file) and
/// the error name.
const PAGING_UART_NOT_RAM: &str = "0x0000000009000000 NotRam";
/// The riscv64 refusals of the UART and of a firmware frame (the RISC-V layout in `layout.rs`; a
/// test reads that file), and the `sstatus` line.
const PAGING_RISCV_UART_NOT_RAM: &str = "0x0000000010000000 NotRam";
const PAGING_RISCV_FIRMWARE_NOT_RAM: &str = "0x0000000080000000 NotRam";
const PAGING_SUM_CLEAR: &str = "mm: sstatus SUM clear";
/// The last line of a passing run (a whole line, xtask-14).
const PAGING_PASS: &str = "mm: all checks passed";
/// A failure line (`mm: FAIL <what>`); any log line starting with it fails the run.
const PAGING_FAIL: &str = "mm: FAIL";
/// The line after a failure, with its newline: the wait ends on it, so the log holds the whole
/// failure (xtask-14).
const PAGING_STOPPED: &str = "mm: stopped\n";
/// The value the kernel writes to the user page and reads back.
const PAGING_VALUE: u64 = 0xa5a5_a5a5_a5a5_a5a5;

/// The lines of an `--entry` run (spec 036 section 4.5), copies of the `LINE_*` constants and
/// formats of `kernel::call` (`crates/kernel/src/call.rs`); a test reads that file.
///
/// ```text
/// entry: user mode pc=0x<hex> sp=0x<hex>
/// entry: call 0x7e570001 args ok regs ok pc ok
/// entry: guest verdict pass
/// entry: all checks passed
/// entry: stopped
/// ```
const ENTRY_USER_MODE: &str = "entry: user mode pc=0x";
/// Whole lines, in order, after the user-mode line.
const ENTRY_LINES: [&str; 3] = [
    "entry: call 0x7e570001 args ok regs ok pc ok",
    "entry: guest verdict pass",
    "entry: all checks passed",
];
/// The last line of a run, pass or fail; the wait ends on it.
const ENTRY_STOPPED: &str = "entry: stopped";
/// A failure line (`entry: FAIL <what>`); any log line starting with it fails the run.
const ENTRY_FAIL: &str = "entry: FAIL";

/// Judges a finished wait. `found` is the index into [`wait_markers`] that appeared first.
/// Without `panic`, the banner marker must also be in `log`.
fn verdict(
    found: Result<Option<usize>, String>,
    panic: bool,
    banner: &str,
    log: &str,
) -> Result<(), String> {
    let trap_indices = if panic { [1, 2] } else { [2, 3] };
    if matches!(found, Ok(Some(i)) if trap_indices.contains(&i)) {
        let line = log
            .lines()
            .find(|l| l.starts_with("trap: "))
            .unwrap_or("trap: ");
        return Err(format!(
            "an unexpected exception (`{}`); last lines of the log:\n{}",
            escape_control(line),
            log_tail(log)
        ));
    }
    if !panic && found == Ok(Some(1)) {
        return Err(format!(
            "the kernel reported `cap: FAIL`; last lines of the log:\n{}",
            log_tail(log)
        ));
    }
    outcome(found.map(|f| f.is_some()), log)?;
    if !panic && !log.contains(banner) {
        return Err(format!(
            "`cap: all checks passed` appeared without the banner marker `{banner}`; last lines \
             of the log:\n{}",
            log_tail(log)
        ));
    }
    Ok(())
}

/// The line of `log` that starts with `prefix`, searching from line `from`; its index and text.
fn find_line<'a>(log: &'a str, from: usize, prefix: &str) -> Option<(usize, &'a str)> {
    log.lines()
        .enumerate()
        .skip(from)
        .find(|(_, l)| l.starts_with(prefix))
}

/// The hex number after `0x` at the start of `text` (digits only), if any.
fn hex_prefix(text: &str) -> Option<u64> {
    let digits = text.strip_prefix("0x")?;
    let n = digits.bytes().take_while(u8::is_ascii_hexdigit).count();
    u64::from_str_radix(&digits[..n], 16).ok()
}

/// Judges a `--fault` run (spec 032 R7). `found` indexes [`wait_markers`] for `Mode::Fault`.
/// Passes only when the log has the banner, the pass line, the trigger line and, after it, a report
/// line for `arch` with the expected cause name, an `addr` of the expected form, and `pc` equal to
/// the trigger address.
fn fault_verdict(
    found: Result<Option<usize>, String>,
    facts: &RunFacts,
    arch: &str,
    banner: &str,
    log: &str,
) -> Result<(), String> {
    match found {
        Ok(Some(1)) => {
            return Err(format!(
                "the kernel reported `cap: FAIL`; last lines of the log:\n{}",
                log_tail(log)
            ));
        }
        Ok(Some(2)) => {
            return Err(format!(
                "a trap while reporting a trap (`trap: nested`); last lines of the log:\n{}",
                log_tail(log)
            ));
        }
        other => outcome(other.map(|f| f.is_some()), log)?,
    }
    let fail = |what: String| Err(format!("{what}; last lines of the log:\n{}", log_tail(log)));
    if !log.contains(banner) {
        return fail(format!("the banner marker `{banner}` is missing"));
    }
    if !log.contains("cap: all checks passed") {
        return fail("`cap: all checks passed` is missing".to_string());
    }
    let Some((at, trigger)) = find_line(log, 0, "fault test: trigger at ") else {
        return fail("the `fault test: trigger at 0x<a>` line is missing".to_string());
    };
    let Some(address) = hex_prefix(&trigger["fault test: trigger at ".len()..]) else {
        return fail("the trigger line has no hex address".to_string());
    };
    let head = format!("trap: {arch} ");
    let Some((_, report)) = find_line(log, at, &head) else {
        return fail(format!("no `{head}...` report line after the trigger"));
    };
    let rest = &report[head.len()..];
    let Some((cause, fields)) = rest.split_once(" cause=0x") else {
        return fail("the report line has no `cause=`".to_string());
    };
    if cause != facts.fault_cause {
        return fail(format!(
            "the report names `{}`, expected `{}`",
            escape_control(cause),
            facts.fault_cause
        ));
    }
    let mut pc = None;
    let mut addr = None;
    for field in fields.split(' ') {
        if let Some(v) = field.strip_prefix("pc=") {
            pc = hex_prefix(v);
        } else if let Some(v) = field.strip_prefix("addr=") {
            addr = Some(v);
        }
    }
    if pc != Some(address) {
        return fail(format!(
            "the report's pc is {pc:x?}, expected the trigger address {address:#x}"
        ));
    }
    let addr_ok = match addr {
        Some("none") => !facts.fault_addr,
        Some(v) => facts.fault_addr && hex_prefix(v).is_some(),
        None => false,
    };
    if !addr_ok {
        return fail(format!(
            "the report's addr is {addr:?}, expected {}",
            if facts.fault_addr { "a value" } else { "none" }
        ));
    }
    Ok(())
}

/// Judges a `--hext` run (spec 044 R1, R3, R4). `found` indexes [`wait_markers`] for
/// `Mode::Hext { no_h }`. Positive: the banner, `cap: all checks passed`, the probe line, the
/// `hstatus` line, the `hgatp` line with `sv39x4=yes` and `bare=yes`, and `hext: present` as the
/// last line, in that order, with no `trap:` line. Negative: the banner, the pass line, the probe
/// line, then a report of `facts.hext_cause` with cause 2, `pc` equal to the probe address and
/// `addr=none`; no `hext: hstatus` line, and no `hext:` line after the report.
fn hext_verdict(
    found: Result<Option<usize>, String>,
    facts: &RunFacts,
    arch: &str,
    banner: &str,
    no_h: bool,
    log: &str,
) -> Result<(), String> {
    let unexpected = match found {
        Ok(Some(1)) => Some("the kernel reported `cap: FAIL`"),
        Ok(Some(2)) => Some("a trap while reporting a trap (`trap: nested`)"),
        Ok(Some(3)) if no_h => {
            Some("`hext: present` appeared although the H extension was turned off")
        }
        Ok(Some(3)) => Some("a trap in the positive run (`trap: stopped`)"),
        other => {
            outcome(other.map(|f| f.is_some()), log)?;
            None
        }
    };
    if let Some(what) = unexpected {
        return Err(format!("{what}; last lines of the log:\n{}", log_tail(log)));
    }
    let fail = |what: String| Err(format!("{what}; last lines of the log:\n{}", log_tail(log)));
    if !log.contains(banner) {
        return fail(format!("the banner marker `{banner}` is missing"));
    }
    let Some((cap, _)) = find_line(log, 0, "cap: all checks passed") else {
        return fail("`cap: all checks passed` is missing".to_string());
    };
    let probe_head = HEXT_PROBE_HEAD;
    let Some((probe, probe_line)) = find_line(log, cap + 1, probe_head) else {
        return fail("the `hext: probe at 0x<a>` line is missing after the capability line".into());
    };
    if no_h {
        return hext_negative_verdict(facts, arch, log, probe, &probe_line[probe_head.len()..]);
    }
    if let Some(line) = log.lines().find(|l| l.starts_with("trap:")) {
        return fail(format!(
            "a trap in the positive run (`{}`)",
            escape_control(line)
        ));
    }
    let Some((hstatus, _)) = find_line(log, probe + 1, HEXT_HSTATUS_HEAD) else {
        return fail("the `hext: hstatus=0x<h>` line is missing after the probe line".to_string());
    };
    let hgatp_head = HEXT_HGATP_HEAD;
    let Some((_, hgatp)) = find_line(log, hstatus + 1, hgatp_head) else {
        return fail("the `hext: hgatp ...` line is missing after the hstatus line".to_string());
    };
    let has = |word: &str| hgatp[hgatp_head.len()..].split(' ').any(|w| w == word);
    if !(has("sv39x4=yes") && has("bare=yes")) {
        return fail(format!(
            "the hgatp line `{}` lacks `sv39x4=yes` or `bare=yes`",
            escape_control(hgatp)
        ));
    }
    let last = log.lines().rev().find(|l| !l.trim().is_empty());
    if last.map(str::trim_end) != Some(HEXT_PRESENT.trim_end()) {
        return fail("`hext: present` is not the last line".to_string());
    }
    Ok(())
}

/// The negative half of [`hext_verdict`]; `probe` is the probe line's index and `address` the text
/// after `hext: probe at `.
fn hext_negative_verdict(
    facts: &RunFacts,
    arch: &str,
    log: &str,
    probe: usize,
    address: &str,
) -> Result<(), String> {
    let fail = |what: String| Err(format!("{what}; last lines of the log:\n{}", log_tail(log)));
    let Some(address) = hex_prefix(address) else {
        return fail("the probe line has no hex address".to_string());
    };
    if let Some(line) = log.lines().find(|l| l.starts_with("hext: hstatus")) {
        return fail(format!(
            "`{}` appeared although the probe should trap",
            escape_control(line)
        ));
    }
    let head = format!("trap: {arch} ");
    let Some((at, report)) = find_line(log, probe + 1, &head) else {
        return fail(format!("no `{head}...` report line after the probe line"));
    };
    let rest = &report[head.len()..];
    let Some((cause, fields)) = rest.split_once(" cause=0x") else {
        return fail("the report line has no `cause=`".to_string());
    };
    let want = facts.hext_cause.unwrap_or("");
    if cause != want {
        return fail(format!(
            "the report names `{}`, expected `{want}`",
            escape_control(cause)
        ));
    }
    let mut code = None;
    let mut pc = None;
    let mut addr = None;
    for (i, field) in fields.split(' ').enumerate() {
        if i == 0 {
            code = u64::from_str_radix(field, 16).ok();
        } else if let Some(v) = field.strip_prefix("pc=") {
            pc = hex_prefix(v);
        } else if let Some(v) = field.strip_prefix("addr=") {
            addr = Some(v);
        }
    }
    if code != Some(2) {
        return fail(format!(
            "the report's cause code is {code:x?}, expected 0x2"
        ));
    }
    if pc != Some(address) {
        return fail(format!(
            "the report's pc is {pc:x?}, expected the probe address {address:#x}"
        ));
    }
    if addr != Some("none") {
        return fail(format!("the report's addr is {addr:?}, expected none"));
    }
    if let Some(line) = log.lines().skip(at + 1).find(|l| l.starts_with("hext:")) {
        return fail(format!(
            "`{}` appeared after the trap report",
            escape_control(line)
        ));
    }
    Ok(())
}

/// Whether `text` is `0x` and 16 hex digits.
fn is_hex18(text: &str) -> bool {
    text.len() == 18 && hex_prefix(text).is_some()
}

/// Whether `line` is `prefix`, then `0x` and 16 hex digits, then exactly `suffix`.
fn is_hex_line(line: &str, prefix: &str, suffix: &str) -> bool {
    line.strip_prefix(prefix)
        .and_then(|r| r.strip_suffix(suffix))
        .is_some_and(is_hex18)
}

/// A line's description (for the error) and the test of it.
type LineCheck = (String, Box<dyn Fn(&str) -> bool>);

/// The lines of an aarch64 or riscv64 `--paging` run, in order, as printed by
/// `crates/kernel-image/src/boot/paging_checks_high.rs`. riscv64's user-page line has no read
/// back, and it has two lines of its own.
fn high_half_paging_lines(riscv: bool) -> Vec<LineCheck> {
    let hex = |prefix: String, suffix: String| -> LineCheck {
        let what = format!("{prefix}0x<a>{suffix}");
        (
            what,
            Box::new(move |l: &str| is_hex_line(l, &prefix, &suffix)),
        )
    };
    let value = format!("{PAGING_VALUE:#018x}");
    let mut lines = vec![
        hex(
            PAGING_ARENA.to_string(),
            format!("{PAGING_FRAMES}{PAGING_ARENA_FRAMES}"),
        ),
        if riscv {
            // `satp.MODE` 8 (Sv39) is the first hex digit.
            let prefix = format!("{PAGING_SWITCHED} satp=");
            (
                format!("{prefix}0x8<a>"),
                Box::new(move |l: &str| {
                    is_hex_line(l, &prefix, "") && l[prefix.len()..].starts_with("0x8")
                }),
            )
        } else {
            hex(format!("{PAGING_SWITCHED} ttbr1="), String::new())
        },
        hex(
            PAGING_DIRECT.to_string(),
            format!("{PAGING_READ_BACK}{value}"),
        ),
        hex(PAGING_GUARD.to_string(), PAGING_UNMAPPED.to_string()),
    ];
    if riscv {
        lines.push((
            format!("{PAGING_USER}0x<v> -> 0x<p>"),
            Box::new(|l: &str| {
                l.strip_prefix(PAGING_USER)
                    .and_then(|r| r.split_once(" -> "))
                    .is_some_and(|(v, p)| is_hex18(v) && is_hex18(p))
            }),
        ));
    } else {
        let user_value = value.clone();
        lines.push((
            format!("{PAGING_USER}0x<v> -> 0x<p>{PAGING_READ_BACK}{value}"),
            Box::new(move |l: &str| user_page_value(l) == Some(&user_value)),
        ));
    }
    let refused = |error: &str| hex(PAGING_REFUSED.to_string(), error.to_string());
    lines.push(refused(PAGING_REFUSED_ERROR));
    // The high root and one more allocated table frame.
    lines.push(refused(PAGING_TABLE_FRAME));
    lines.push(refused(PAGING_TABLE_FRAME));
    lines.push(refused(PAGING_NOT_USER));
    let whole =
        |line: String| -> LineCheck { (line.clone(), Box::new(move |l: &str| l == line.as_str())) };
    if riscv {
        for page in [PAGING_RISCV_UART_NOT_RAM, PAGING_RISCV_FIRMWARE_NOT_RAM] {
            lines.push(whole(format!("{PAGING_REFUSED}{page}")));
        }
    } else {
        lines.push(whole(format!("{PAGING_REFUSED}{PAGING_UART_NOT_RAM}")));
    }
    for (write, execute) in [(false, false), (true, false), (false, true), (true, true)] {
        lines.push(refused(&format!("{PAGING_IMAGE_FRAME}{write} x={execute}")));
    }
    if riscv {
        lines.push(whole(PAGING_SUM_CLEAR.to_string()));
    }
    lines.push(whole(PAGING_PASS.to_string()));
    lines
}

/// Whether the page number on the `satp` line (bits 43:0) is that of the arena line's first
/// frame, which is the root the riscv64 mapper allocates. The guest compares `satp` with its
/// root exactly; this ties the two printed numbers in the log.
fn satp_names_the_arena(lines: &[&str]) -> bool {
    let hex_after = |prefix: &str| {
        let rest = lines.iter().find_map(|l| l.strip_prefix(prefix))?;
        u64::from_str_radix(rest.split(' ').next()?, 16).ok()
    };
    let satp = hex_after(&format!("{PAGING_SWITCHED} satp=0x"));
    let arena = hex_after(&format!("{PAGING_ARENA}0x"));
    matches!((satp, arena), (Some(s), Some(a)) if s & ((1 << 44) - 1) == a >> 12)
}

/// Judges a `--paging` run (spec 033 R11, spec 049 R5). `found` indexes [`wait_markers`] for
/// `Mode::Paging`. Passes only when the log has the banner, `cap: all checks passed`, then in
/// order the whole lines of `form`: on `x86_64` `mm: tables switched ...`, the user page read
/// back, the `UpperHalf` refusal and the pass line; on aarch64 and riscv64 every line of
/// [`high_half_paging_lines`].
fn paging_verdict(
    found: Result<Option<usize>, String>,
    form: Paging,
    banner: &str,
    log: &str,
) -> Result<(), String> {
    let failure = log.lines().find(|l| l.starts_with(PAGING_FAIL));
    match found {
        Ok(Some(1)) => {
            let line = failure.unwrap_or(PAGING_FAIL);
            return Err(format!(
                "the kernel reported `{}`; last lines of the log:\n{}",
                escape_control(line),
                log_tail(log)
            ));
        }
        Ok(Some(2 | 3)) => {
            let line = log
                .lines()
                .find(|l| l.starts_with("trap: "))
                .unwrap_or("trap: ");
            return Err(format!(
                "an unexpected exception (`{}`); last lines of the log:\n{}",
                escape_control(line),
                log_tail(log)
            ));
        }
        other => outcome(other.map(|f| f.is_some()), log)?,
    }
    let fail = |what: String| Err(format!("{what}; last lines of the log:\n{}", log_tail(log)));
    if let Some(line) = failure {
        return fail(format!("the kernel reported `{}`", escape_control(line)));
    }
    if !log.contains(banner) {
        return fail(format!("the banner marker `{banner}` is missing"));
    }
    let lines: Vec<&str> = log.lines().collect();
    let Some(cap) = lines.iter().position(|l| *l == "cap: all checks passed") else {
        return fail("`cap: all checks passed` is missing".to_string());
    };
    let find = |from: usize, ok: &dyn Fn(&str) -> bool| {
        lines
            .iter()
            .enumerate()
            .skip(from)
            .find(|(_, l)| ok(l))
            .map(|(i, _)| i + 1)
    };
    if form != Paging::X86_64 {
        let mut next = cap + 1;
        for (what, ok) in high_half_paging_lines(form == Paging::Riscv64) {
            let Some(after) = find(next, &*ok) else {
                return fail(format!("no `{what}` line in its place"));
            };
            next = after;
        }
        if form == Paging::Riscv64 && !satp_names_the_arena(&lines[cap + 1..]) {
            return fail("the `satp` page number is not the arena's first frame".to_string());
        }
        return Ok(());
    }
    let Some(next) = find(cap + 1, &|l| {
        l.starts_with(&format!("{PAGING_SWITCHED} cr3=0x"))
    }) else {
        return fail(format!(
            "`{PAGING_SWITCHED} cr3=0x<a>` is missing after the capability line"
        ));
    };
    let want = format!("{PAGING_VALUE:#018x}");
    let Some(next) = find(next, &|l| user_page_value(l) == Some(&want)) else {
        return fail(format!(
            "no `{PAGING_USER}0x<v> -> 0x<p>{PAGING_READ_BACK}{want}` line after the switch"
        ));
    };
    let Some(next) = find(next, &|l| {
        is_hex_line(l, PAGING_REFUSED, PAGING_REFUSED_ERROR)
    }) else {
        return fail(format!(
            "no `{PAGING_REFUSED}0x<v>{PAGING_REFUSED_ERROR}` line after the user page"
        ));
    };
    if find(next, &|l| l == PAGING_PASS).is_none() {
        return fail(format!("`{PAGING_PASS}` is missing after the refusal"));
    }
    Ok(())
}

/// Judges an `--entry` run (spec 036 R8). `found` indexes [`wait_markers`] for `Mode::Entry`.
/// Passes only when the log has the banner, `cap: all checks passed`, then in this order the
/// lines `entry: user mode pc=0x..`, the three of [`ENTRY_LINES`] and `entry: stopped`, and no
/// `entry: FAIL` line, `trap:` report or `trap: nested`.
fn entry_verdict(
    found: Result<Option<usize>, String>,
    banner: &str,
    log: &str,
) -> Result<(), String> {
    let fail = |what: String| Err(format!("{what}; last lines of the log:\n{}", log_tail(log)));
    if let Some(line) = log.lines().find(|l| l.starts_with("trap: ")) {
        // The first `trap:` line: a report's head or `trap: nested`.
        return fail(format!(
            "an unexpected exception (`{}`)",
            escape_control(line)
        ));
    }
    if let Some(line) = log.lines().find(|l| l.starts_with(ENTRY_FAIL)) {
        return fail(format!("the kernel reported `{}`", escape_control(line)));
    }
    if matches!(found, Ok(Some(1 | 2))) {
        return fail("an unexpected exception (`trap: `)".to_string());
    }
    outcome(found.map(|f| f.is_some()), log)?;
    if !log.contains(banner) {
        return fail(format!("the banner marker `{banner}` is missing"));
    }
    let lines: Vec<&str> = log.lines().collect();
    if !lines.contains(&"cap: all checks passed") {
        return fail("`cap: all checks passed` is missing".to_string());
    }
    // Each wanted line's position in the log (its first one), so a missing line and a line out
    // of order are told apart.
    let wanted = std::iter::once(ENTRY_USER_MODE)
        .chain(ENTRY_LINES)
        .chain([ENTRY_STOPPED]);
    let mut previous: Option<(usize, &str)> = None;
    for want in wanted {
        let at = lines.iter().position(|l| {
            if want == ENTRY_USER_MODE {
                user_mode_line_ok(l)
            } else {
                *l == want
            }
        });
        let Some(at) = at else {
            return fail(format!("the `{want}` line is missing"));
        };
        if let Some((before, name)) = previous
            && at < before
        {
            return fail(format!("`{want}` is out of order (before `{name}`)"));
        }
        previous = Some((at, want));
    }
    Ok(())
}

/// Judges an `--entry` run that ends in the user program's fault (spec 038 section 4.6, spec 049
/// section 4.6). `found` indexes [`wait_markers`] for `Mode::Entry` with `entry_ends_in_fault`.
/// Passes only when the log has the banner, `cap: all checks passed`, then in order
/// `entry: user mode pc=0x..`, the architecture's [`EntryFault`](crate::targets::EntryFault) lines, its fault report whose
/// `addr=` is the image start (the load address, as `{:#018x}`) and whose user-mode field has the
/// expected value, and `trap: stopped`; and no `entry: FAIL`, `entry: stopped` or `trap: nested`
/// line.
fn entry_fault_verdict(
    found: Result<Option<usize>, String>,
    facts: &RunFacts,
    banner: &str,
    log: &str,
) -> Result<(), String> {
    let fail = |what: String| Err(format!("{what}; last lines of the log:\n{}", log_tail(log)));
    let Some(expected) = facts.entry_ends_in_fault else {
        return fail("this architecture's run does not end in a fault".to_string());
    };
    let lines: Vec<&str> = log.lines().collect();
    if let Some(line) = lines.iter().find(|l| l.starts_with(TRAP_NESTED.trim_end())) {
        return fail(format!(
            "a trap while reporting a trap (`{}`)",
            escape_control(line)
        ));
    }
    if let Some(line) = lines.iter().find(|l| l.starts_with(ENTRY_FAIL)) {
        return fail(format!("the kernel reported `{}`", escape_control(line)));
    }
    if matches!(found, Ok(Some(1 | 2))) {
        return fail("the run stopped before the user-mode fault report".to_string());
    }
    outcome(found.map(|f| f.is_some()), log)?;
    if !log.contains(banner) {
        return fail(format!("the banner marker `{banner}` is missing"));
    }
    if !lines.contains(&"cap: all checks passed") {
        return fail("`cap: all checks passed` is missing".to_string());
    }
    // The wait ends on `trap: stopped`, so a later `entry: stopped` is only seen if it came first.
    if lines.contains(&ENTRY_STOPPED) {
        return fail(format!("the run printed `{ENTRY_STOPPED}`"));
    }
    let mut previous: Option<(usize, &str)> = None;
    let wanted = std::iter::once(ENTRY_USER_MODE)
        .chain(expected.lines.iter().copied())
        .chain([expected.report_head]);
    for want in wanted {
        let at = lines.iter().position(|l| match want {
            ENTRY_USER_MODE => user_mode_line_ok(l),
            _ if want == expected.report_head => l.starts_with(want),
            _ => *l == want,
        });
        let Some(at) = at else {
            return fail(if want == expected.report_head {
                format!("the fault report (`{want}..`) is missing")
            } else {
                format!("the `{want}` line is missing")
            });
        };
        if let Some((before, name)) = previous
            && at < before
        {
            return fail(format!("`{want}` is out of order (before `{name}`)"));
        }
        previous = Some((at, want));
    }
    // The report: its head line, the register lines and `trap: stopped`.
    let (at, _) = previous.unwrap_or((0, ""));
    let head = lines[at];
    let Some(stopped) = lines[at..].iter().position(|l| *l == "trap: stopped") else {
        return fail("the report has no closing `trap: stopped` line".to_string());
    };
    let expected_addr = format!("{:#018x}", facts.load_address);
    let head_addr = head.split(' ').find_map(|f| f.strip_prefix("addr="));
    if head_addr != Some(expected_addr.as_str()) {
        return fail(format!(
            "the report's addr is {head_addr:?}, expected the image start {expected_addr}"
        ));
    }
    let (field, evidence) = expected.user_field;
    let found_value = lines[at + 1..at + stopped]
        .iter()
        .flat_map(|l| l.split_whitespace())
        .find_map(|f| f.strip_prefix(field)?.strip_prefix('='));
    let (ok, wanted) = match evidence {
        UserEvidence::Equals(value) => (found_value == Some(value), value.to_string()),
        UserEvidence::BitClear(bit) => (
            found_value
                .and_then(hex_prefix)
                .is_some_and(|v| v & (1 << bit) == 0),
            format!("bit {bit} clear"),
        ),
    };
    if !ok {
        return fail(format!(
            "the report's {field} is {found_value:?}, expected {wanted} (user mode)"
        ));
    }
    Ok(())
}

/// Whether `line` is `entry: user mode pc=0x<hex> sp=0x<hex>`.
fn user_mode_line_ok(line: &str) -> bool {
    line.strip_prefix("entry: user mode pc=")
        .and_then(|r| r.split_once(" sp="))
        .is_some_and(|(pc, sp)| {
            hex_prefix(pc).is_some() && hex_prefix(sp).is_some() && !sp.contains(' ')
        })
}

/// The read-back text of a whole `mm: user page 0x<v> -> 0x<p> read back 0x<n>` line.
fn user_page_value(line: &str) -> Option<&str> {
    let rest = line.strip_prefix(PAGING_USER)?;
    let (virt, rest) = rest.split_once(" -> ")?;
    let (phys, value) = rest.split_once(PAGING_READ_BACK)?;
    (is_hex18(virt) && is_hex18(phys) && is_hex18(value)).then_some(value)
}

/// The exit result of `run`: `Ok` only when the marker appeared; otherwise an error with the last
/// 10 lines of `log`, control characters escaped (lesson xtask-10).
fn outcome(found: Result<bool, String>, log: &str) -> Result<(), String> {
    match found {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!(
            "the marker did not appear within {} s; last lines of the log:\n{}",
            DEADLINE.as_secs(),
            log_tail(log)
        )),
        Err(e) if e.contains("cannot start") => {
            Err(format!("{e}; install QEMU (macOS: `brew install qemu`)"))
        }
        Err(e) => Err(e),
    }
}

/// Everything `run` works out before booting: looked up and built once, then booted once or `N`
/// times.
struct Prepared {
    facts: RunFacts,
    args: Vec<String>,
    log: PathBuf,
    markers: Vec<String>,
    banner: String,
}

/// Looks up the architecture's facts, builds the image, stages the volume and builds the QEMU
/// arguments. Nothing is booted.
fn prepare(arch: Arch, mode: Mode, release: bool) -> Result<Prepared, String> {
    // Looked up once, before any build: a missing entry, Limine binary or firmware fails here.
    let facts = facts(arch)?;
    let root = repository_root()?;
    let uefi_inputs = match facts.boot {
        Boot::Kernel => None,
        Boot::LimineUefi => Some((
            require_limine(&root)?,
            find_firmware(&SystemRunner, UEFI_FIRMWARE)?,
        )),
    };
    let volume = volume_dir(&root, arch);
    if let Some((_, fw)) = &uefi_inputs {
        // Before the build: a path QEMU cannot carry fails early.
        drive_path(fw, "firmware")?;
        drive_path(&volume, "volume")?;
    }
    let elf = build_elf(arch, mode, release)?;
    if let Some((limine, _)) = &uefi_inputs {
        stage_volume(&volume, limine, &elf)?;
    }
    let firmware = uefi_inputs.map_or_else(PathBuf::new, |(_, fw)| fw);
    let mut args = qemu_args(
        &facts,
        &elf,
        &Uefi {
            firmware: &firmware,
            volume: &volume,
        },
    )?;
    args.extend(mode_args(mode).iter().map(ToString::to_string));
    let log = log_path(&root, arch);
    let markers = wait_markers(&facts, mode);
    let banner = marker(&facts, false);
    Ok(Prepared {
        facts,
        args,
        log,
        markers,
        banner,
    })
}

/// Boots the prepared image once, from a removed log, and judges the log.
fn boot_once(arch: Arch, mode: Mode, prepared: &Prepared) -> Result<(), String> {
    let Prepared {
        facts,
        args,
        log,
        markers,
        banner,
    } = prepared;
    // A stale log from an earlier boot must not be read as this boot's.
    match std::fs::remove_file(log) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("cannot remove {}: {e}", log.display())),
    }
    let wanted: Vec<&str> = markers.iter().map(String::as_str).collect();
    let found = run_one_any(facts.qemu, args, &wanted, DEADLINE, log);
    let text = std::fs::read_to_string(log).unwrap_or_default();
    judge(arch, mode, facts, banner, found, &text)
}

/// Judges a finished wait of `mode` on `arch` from its log.
fn judge(
    arch: Arch,
    mode: Mode,
    facts: &RunFacts,
    banner: &str,
    found: Result<Option<usize>, String>,
    text: &str,
) -> Result<(), String> {
    let stopped_at = wait_markers(facts, mode)
        .iter()
        .position(|m| m == PAGING_STOPPED);
    if mode != Mode::Paging && matches!(found, Ok(Some(i)) if Some(i) == stopped_at) {
        let line = text
            .lines()
            .find(|l| l.starts_with(PAGING_FAIL))
            .unwrap_or(PAGING_FAIL);
        return Err(format!(
            "the kernel reported `{}`; last lines of the log:\n{}",
            escape_control(line),
            log_tail(text)
        ));
    }
    match mode {
        Mode::Entry if facts.entry_ends_in_fault.is_some() => {
            entry_fault_verdict(found, facts, banner, text)
        }
        Mode::Entry => entry_verdict(found, banner, text),
        Mode::Fault => fault_verdict(found, facts, arch.name(), banner, text),
        Mode::Hext { no_h } => hext_verdict(found, facts, arch.name(), banner, no_h, text),
        Mode::Paging => paging_verdict(found, facts.paging, banner, text),
        Mode::Normal | Mode::Panic => {
            let panic = mode == Mode::Panic;
            verdict(found, panic, banner, text)?;
            location_outcome(panic, text)
        }
    }
}

/// `cargo xtask run --arch <arch> [--release] [--panic|--fault|--paging|--entry|--hext [--no-h]]`,
/// and with `--repeat <N>` (Normal mode only) the same image booted `N` times after one build.
pub(crate) fn run(
    arch: Arch,
    mode: Mode,
    repeat: Option<u32>,
    release: bool,
) -> Result<(), String> {
    let prepared = prepare(arch, mode, release)?;
    if let Some(n) = repeat {
        return repeat_boots(arch.name(), n, &prepared.log, |_| {
            boot_once(arch, mode, &prepared)
        });
    }
    boot_once(arch, mode, &prepared)?;
    println!("{}: marker `{}` seen", arch.name(), prepared.markers[0]);
    Ok(())
}

/// Boots `n` times with `boot(i)` (`i` from 1), all of them even after a failure. The log of a
/// failed boot is kept as `<arch>-fail-<i>.log` beside `log` (stale `<arch>-fail-*.log` files are
/// removed first). Prints `repeat <arch>: <passed>/<n> boots passed` last, and returns it as the
/// error when any boot failed.
fn repeat_boots(
    arch: &str,
    n: u32,
    log: &Path,
    mut boot: impl FnMut(u32) -> Result<(), String>,
) -> Result<(), String> {
    let dir = log.parent().unwrap_or_else(|| Path::new("."));
    let prefix = format!("{arch}-fail-");
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with(&prefix) && name.ends_with(".log") {
                std::fs::remove_file(entry.path())
                    .map_err(|e| format!("cannot remove {}: {e}", entry.path().display()))?;
            }
        }
    }
    let mut passed = 0;
    for i in 1..=n {
        match boot(i) {
            Ok(()) => passed += 1,
            Err(e) => {
                let kept = dir.join(format!("{prefix}{i}.log"));
                let note = match std::fs::copy(log, &kept) {
                    Ok(_) => format!("log kept as {}", kept.display()),
                    Err(c) => format!("no log kept: {c}"),
                };
                eprintln!("{arch}: boot {i}/{n} failed ({note}): {e}");
            }
        }
    }
    let summary = format!("repeat {arch}: {passed}/{n} boots passed");
    println!("{summary}");
    if passed == n { Ok(()) } else { Err(summary) }
}

/// Sets the switch `flag`, or says that `name` was given twice.
fn set_once(flag: &mut bool, name: &str) -> Result<(), String> {
    if std::mem::replace(flag, true) {
        return Err(format!("`{name}` given twice"));
    }
    Ok(())
}

/// Parses what follows `build` or `run`: `--arch <a>` once, `--release` at most once (the `bool`
/// returned), and for `run` one of `--panic`,
/// `--fault`, `--paging`, `--entry` and `--hext`, at most once, and `--hext` only where `hext_cause` is set (refused
/// otherwise: the H extension is RISC-V's). `--no-h` (once, `run` only) needs `--hext` and turns
/// the extension off in QEMU for the negative run. `run` also takes `--repeat <N>` (1 to 100, once, not
/// with a mode flag): it boots the one built image `N` times.
pub(crate) fn parse_flags(
    command: &str,
    args: &[&str],
) -> Result<(Arch, Mode, Option<u32>, bool), String> {
    let allow_mode = command == "run";
    let mut arch = None;
    let mut release = false;
    let mut repeat = None;
    let mut no_h = false;
    let mut mode = Mode::Normal;
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        match arg {
            "--arch" => {
                if arch.is_some() {
                    return Err("`--arch` given twice".to_string());
                }
                arch = Some(match rest.next() {
                    Some(&name) => Arch::from_name(name).ok_or_else(|| {
                        format!("unknown architecture `{name}` (x86_64, aarch64, riscv64)")
                    })?,
                    None => return Err("`--arch` needs x86_64, aarch64 or riscv64".to_string()),
                });
            }
            "--release" => set_once(&mut release, arg)?,
            "--repeat" if allow_mode => {
                if repeat.is_some() {
                    return Err("`--repeat` given twice".to_string());
                }
                let text = rest
                    .next()
                    .ok_or_else(|| format!("`--repeat` needs a count from 1 to {MAX_REPEAT}"))?;
                repeat = match text.parse::<u32>() {
                    Ok(n) if (1..=MAX_REPEAT).contains(&n) => Some(n),
                    _ => {
                        return Err(format!(
                            "`--repeat` needs a count from 1 to {MAX_REPEAT}, got `{text}`"
                        ));
                    }
                };
            }
            "--no-h" if allow_mode => set_once(&mut no_h, arg)?,
            "--panic" | "--fault" | "--paging" | "--entry" | "--hext" if allow_mode => {
                let this = match arg {
                    "--panic" => Mode::Panic,
                    "--fault" => Mode::Fault,
                    "--entry" => Mode::Entry,
                    "--hext" => Mode::Hext { no_h: false },
                    _ => Mode::Paging,
                };
                if mode == this {
                    return Err(format!("`{arg}` given twice"));
                }
                if mode != Mode::Normal {
                    return Err(
                        "`--panic`, `--fault`, `--paging`, `--entry` and `--hext` cannot be combined"
                            .to_string(),
                    );
                }
                mode = this;
            }
            _ if arg.starts_with('-') => {
                return Err(format!("unknown flag `{arg}` for `{command}`"));
            }
            _ => return Err(format!("`{command}` takes no argument, got `{arg}`")),
        }
    }
    let arch =
        arch.ok_or_else(|| format!("`{command}` needs `--arch <x86_64|aarch64|riscv64>`"))?;
    if repeat.is_some() && mode != Mode::Normal {
        return Err(
            "`--repeat` cannot be combined with `--panic`, `--fault`, `--paging`, `--entry` or `--hext`"
                .to_string(),
        );
    }
    if no_h {
        if mode != (Mode::Hext { no_h: false }) {
            return Err("`--no-h` needs `--hext`".to_string());
        }
        mode = Mode::Hext { no_h: true };
    }
    if matches!(mode, Mode::Hext { .. }) && arch.run_facts().is_some_and(|f| f.hext_cause.is_none())
    {
        return Err(format!(
            "`--hext` is not available on {}: the H extension is a RISC-V extension",
            arch.name()
        ));
    }
    Ok((arch, mode, repeat, release))
}

#[cfg(test)]
mod tests {
    use super::{
        Mode, PAGING_FAIL, PAGING_PASS, PAGING_REFUSED, PAGING_STOPPED, PAGING_SWITCHED,
        PAGING_USER, PAGING_VALUE,
    };
    use crate::targets::{Arch, Paging};
    use crate::{Command, parse};

    #[test]
    fn build_and_run_parse_for_riscv64() {
        // Mutation: `build` or `run` missing from the match, or the arch dropped.
        assert_eq!(
            parse(&["build", "--arch", "riscv64"]),
            Ok(Command::Build {
                arch: Arch::Riscv64,
                release: false,
            })
        );
        assert_eq!(
            parse(&["run", "--arch", "riscv64"]),
            Ok(Command::Run {
                arch: Arch::Riscv64,
                mode: Mode::Normal,
                repeat: None,
                release: false,
            })
        );
    }

    #[test]
    fn run_panic_flag_sets_panic_in_either_order() {
        // Mutation: `panic` always false, or the flag only read after `--arch`.
        let want = Ok(Command::Run {
            arch: Arch::Riscv64,
            mode: Mode::Panic,
            repeat: None,
            release: false,
        });
        assert_eq!(parse(&["run", "--arch", "riscv64", "--panic"]), want);
        assert_eq!(parse(&["run", "--panic", "--arch", "riscv64"]), want);
    }

    #[test]
    fn other_architectures_parse() {
        // Mutation: the table lists only riscv64 or lacks one of the other two.
        assert_eq!(
            parse(&["build", "--arch", "x86_64"]),
            Ok(Command::Build {
                arch: Arch::X86_64,
                release: false,
            })
        );
        assert_eq!(
            parse(&["run", "--arch", "aarch64"]),
            Ok(Command::Run {
                arch: Arch::Aarch64,
                mode: Mode::Normal,
                repeat: None,
                release: false,
            })
        );
    }

    #[test]
    fn rejected_forms_are_errors() {
        // Each entry is one row of R1; mutation noted beside it.
        for bad in [
            &["build"][..],                                       // default arch
            &["run"],                                             // default arch
            &["build", "--arch"],                                 // missing value
            &["run", "--arch", "--panic"],                        // flag taken as a value
            &["build", "--arch", "riscv64", "--arch", "riscv64"], // last wins
            &["build", "--arch", "sparc"],                        // unknown arch accepted
            &["build", "--arch", "RISCV64"],                      // case-insensitive match
            &["build", "--arch", "riscv64", "--bogus"],           // unknown flag ignored
            &["run", "--arch", "riscv64", "--bogus"],             // unknown flag ignored
            &["build", "--arch", "riscv64", "--panic"],           // panic allowed on build
            &["run", "--arch", "riscv64", "--panic", "--panic"],  // repeat ignored
            &["build", "--arch", "riscv64", "extra"],             // positional ignored
        ] {
            assert!(parse(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn every_architecture_is_runnable() {
        // Mutation: the x86_64 row removed, or `check_runnable` answering from another place.
        for a in Arch::ALL {
            assert_eq!(super::check_runnable(a), Ok(()), "{a:?}");
        }
    }

    #[test]
    fn runnable_exactly_when_the_table_has_run_facts() {
        // Mutation: `check_runnable` decided apart from `run_facts`.
        for a in Arch::ALL {
            assert_eq!(
                super::check_runnable(a).is_ok(),
                a.run_facts().is_some(),
                "{a:?}"
            );
            assert_eq!(super::facts(a).is_ok(), a.run_facts().is_some(), "{a:?}");
        }
    }

    #[test]
    fn arch_names_and_triples_match_the_table() {
        // Mutation: a triple not in TRIPLES, or `from_name` and `name` disagreeing.
        for arch in Arch::ALL {
            assert_eq!(Arch::from_name(arch.name()), Some(arch));
            assert!(crate::targets::TRIPLES.contains(&arch.triple()));
        }
        assert_eq!(Arch::Riscv64.triple(), "riscv64imac-unknown-none-elf");
        assert_eq!(Arch::X86_64.triple(), "x86_64-unknown-none");
        assert_eq!(Arch::Aarch64.triple(), "aarch64-unknown-none-softfloat");
        assert_eq!(Arch::from_name("sparc"), None);
    }

    fn os(list: &[&str]) -> Vec<std::ffi::OsString> {
        list.iter().map(Into::into).collect()
    }

    #[test]
    fn build_args_are_exactly_the_cargo_rustc_line() {
        // Mutation: `--locked` dropped, the JSON message format dropped (`elf_from_messages` then
        // fails with "cargo reported no `bin` executable"), a `--features` argument, the script
        // path off, a flag renamed or reordered, the metadata hash omitted, or a hash that does
        // not come from the argument.
        let root = std::path::Path::new("/r");
        let ld = "link-arg=-T/r/crates/kernel-image/link/riscv64.ld";
        let meta = "metadata=abc123-normal";
        let base = [
            "rustc",
            "--locked",
            "-p",
            "kernel-image",
            "--target",
            "riscv64imac-unknown-none-elf",
            "--message-format=json-render-diagnostics",
        ];
        let mut plain = os(&base);
        plain.extend(os(&["--", "-C", ld, "-C", meta]));
        assert_eq!(
            super::build_args(root, Arch::Riscv64, Mode::Normal, "abc123", false),
            plain
        );
        let mut panic = os(&base);
        panic.extend(os(&["--", "-C", ld, "-C", "metadata=abc123-panic"]));
        assert_eq!(
            super::build_args(root, Arch::Riscv64, Mode::Panic, "abc123", false),
            panic
        );
        // Mutation: hash independent of the argument.
        let other = super::build_args(root, Arch::Riscv64, Mode::Normal, "def456", false);
        assert_ne!(other, plain);
        assert!(other.contains(&"metadata=def456-normal".into()));
    }

    const ALL_MODES: [Mode; 7] = [
        Mode::Normal,
        Mode::Panic,
        Mode::Fault,
        Mode::Paging,
        Mode::Entry,
        Mode::Hext { no_h: false },
        Mode::Hext { no_h: true },
    ];

    fn metadata_of(mode: Mode) -> String {
        let args = super::build_args(
            std::path::Path::new("/r"),
            Arch::Riscv64,
            mode,
            "abc123",
            false,
        );
        let at = args.iter().position(|a| a == "-C").unwrap();
        let meta = args[at + 1..]
            .iter()
            .filter_map(|a| a.to_str()?.strip_prefix("metadata="))
            .next_back()
            .unwrap();
        meta.to_string()
    }

    #[test]
    fn metadata_is_the_hash_and_the_scenario_name_and_differs_per_scenario() {
        // Mutation: the name left out of `-C metadata` (every scenario then shares one cached
        // build, so switching scenario rebuilds; the reported `executable` is the same uplifted
        // path either way), a name from the wrong mode, or the hash dropped.
        assert_eq!(metadata_of(Mode::Panic), "abc123-panic");
        assert_eq!(metadata_of(Mode::Fault), "abc123-fault");
        assert_ne!(metadata_of(Mode::Panic), metadata_of(Mode::Fault));
        for mode in ALL_MODES {
            assert_eq!(
                metadata_of(mode),
                format!("abc123-{}", mode.scenario_name()),
                "{mode:?}"
            );
        }
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
        list.iter().map(|&(k, v)| (k.into(), v.into())).collect()
    }

    #[test]
    fn build_env_replaces_the_parents_boot_scenario_with_the_modes_own() {
        // Mutation: the parent's value kept (it would leak into another mode), the mode's value
        // not added, or a value added for `Normal`, which has none.
        let parent = pairs(&[("PATH", "/bin"), ("BOOT_SCENARIO", "fault")]);
        for mode in ALL_MODES {
            let env = super::build_env(&parent, mode);
            let values: Vec<_> = env
                .iter()
                .filter(|(k, _)| k == "BOOT_SCENARIO")
                .map(|(_, v)| v.to_str().unwrap())
                .collect();
            if mode == Mode::Normal {
                assert!(values.is_empty(), "{mode:?}");
            } else {
                assert_eq!(values, [mode.scenario_name()], "{mode:?}");
            }
            assert!(env.contains(&("PATH".into(), "/bin".into())));
        }
    }

    #[test]
    fn scenario_names_equal_the_kernels_names() {
        // Two lists from two sources (xtask-15, kernel-5): the quoted names of `NAMES` in the
        // kernel's `boot_scenario.rs` and the names `Mode` gives. Mutation: a name misspelt or a
        // scenario added to one side only.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../crates/kernel/src/boot_scenario.rs");
        let text = std::fs::read_to_string(&path).unwrap();
        let line = text
            .lines()
            .find(|l| l.starts_with("pub const NAMES"))
            .expect("NAMES line");
        let list = &line[line.find('=').unwrap()..];
        let names: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
        let quoted = names.len();
        let kernel: std::collections::BTreeSet<&str> = names.into_iter().collect();
        let ours: std::collections::BTreeSet<&str> =
            ALL_MODES.iter().map(|m| m.scenario_name()).collect();
        assert_eq!(kernel, ours);
        assert_eq!(quoted, kernel.len(), "a duplicate name in NAMES");
        assert_eq!(quoted, 6);
    }

    #[test]
    fn only_x86_64_is_linked_static_not_pie() {
        // Mutation: the flag on every architecture, on none, or given twice. rustc's
        // `x86_64-unknown-none` is a static PIE by default, which Limine could slide.
        let root = std::path::Path::new("/r");
        let flag = "relocation-model=static";
        let count = |arch| {
            super::build_args(root, arch, Mode::Normal, "h", false)
                .iter()
                .filter(|a| a.to_str() == Some(flag))
                .count()
        };
        assert_eq!(count(Arch::X86_64), 1);
        assert_eq!(count(Arch::Aarch64), 0);
        assert_eq!(count(Arch::Riscv64), 0);
    }

    #[test]
    fn script_hash_changes_with_the_content() {
        // Mutation: a constant hash, or one that ignores part of the bytes.
        let a = super::script_hash(b". = 0x80200000;");
        assert_eq!(a, super::script_hash(b". = 0x80200000;"));
        assert_ne!(a, super::script_hash(b". = 0x80300000;"));
        assert_ne!(a, super::script_hash(b". = 0x80200000; "));
    }

    #[test]
    fn build_env_removes_the_named_families_and_keeps_the_rest() {
        // Mutation: one family kept, a prefix match too loose (`CARGO_HOME` must survive), or too
        // tight (`CARGO_BUILD_JOBS`), the auto-install guard missing or left at the parent's value.
        let pairs = |list: &[(&str, &str)]| -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
            list.iter().map(|&(k, v)| (k.into(), v.into())).collect()
        };
        let parent = pairs(&[
            ("PATH", "/bin"),
            ("HOME", "/h"),
            ("RUSTUP_TOOLCHAIN", "x"),
            ("CARGO", "/c"),
            ("RUSTC", "/rc"),
            ("RUSTC_WRAPPER", "w"),
            ("RUSTC_WORKSPACE_WRAPPER", "w"),
            ("RUSTDOC", "d"),
            ("RUSTFLAGS", "-D warnings"),
            ("CARGO_ENCODED_RUSTFLAGS", "a"),
            ("CARGO_BUILD_JOBS", "1"),
            ("CARGO_BUILD_TARGET", "t"),
            ("CARGO_TARGET_DIR", "/t"),
            ("CARGO_TARGET_RISCV64IMAC_UNKNOWN_NONE_ELF_RUSTFLAGS", "f"),
            ("CARGO_HOME", "/ch"),
            ("CARGO_BUILDER", "b"),
            ("RUSTUP_HOME", "/rh"),
            ("RUSTUP_AUTO_INSTALL", "1"),
        ]);
        let mut got = super::build_env(&parent, Mode::Normal);
        got.sort();
        let mut want = pairs(&[
            ("PATH", "/bin"),
            ("HOME", "/h"),
            ("CARGO_HOME", "/ch"),
            ("CARGO_BUILDER", "b"),
            ("RUSTUP_HOME", "/rh"),
            ("RUSTUP_AUTO_INSTALL", "0"),
        ]);
        want.sort();
        assert_eq!(got, want);
        // Absent in the parent, still set.
        assert_eq!(
            super::build_env(&[], Mode::Normal),
            pairs(&[("RUSTUP_AUTO_INSTALL", "0")])
        );
    }

    #[test]
    fn build_accepts_release_in_any_position() {
        // Mutation: the flag refused for `build`, ignored, or only read after `--arch`.
        let want = Ok(Command::Build {
            arch: Arch::Riscv64,
            release: true,
        });
        assert_eq!(parse(&["build", "--arch", "riscv64", "--release"]), want);
        assert_eq!(parse(&["build", "--release", "--arch", "riscv64"]), want);
    }

    fn released(mode: Mode, repeat: Option<u32>) -> Command {
        Command::Run {
            arch: Arch::Riscv64,
            mode,
            repeat,
            release: true,
        }
    }

    #[test]
    fn run_accepts_release_in_any_position() {
        // Mutation: the flag refused for `run`, or only read before or after `--arch`.
        let want = Ok(released(Mode::Normal, None));
        assert_eq!(parse(&["run", "--arch", "riscv64", "--release"]), want);
        assert_eq!(parse(&["run", "--release", "--arch", "riscv64"]), want);
    }

    #[test]
    fn release_combines_with_a_mode_flag() {
        // Mutation: `--release` treated as a mode, so it cannot be combined with one.
        let want = Ok(released(Mode::Panic, None));
        assert_eq!(
            parse(&["run", "--arch", "riscv64", "--release", "--panic"]),
            want
        );
        assert_eq!(
            parse(&["run", "--panic", "--arch", "riscv64", "--release"]),
            want
        );
    }

    #[test]
    fn release_combines_with_repeat() {
        // Mutation: `--release` counted as a mode by the `--repeat` check.
        assert_eq!(
            parse(&["run", "--arch", "riscv64", "--repeat", "3", "--release"]),
            Ok(released(Mode::Normal, Some(3)))
        );
    }

    #[test]
    fn release_combines_with_no_h_hext() {
        // Mutation: `--release` lost when `--no-h` rewrites the mode.
        assert_eq!(
            parse(&["run", "--release", "--no-h", "--hext", "--arch", "riscv64"]),
            Ok(released(Mode::Hext { no_h: true }, None))
        );
    }

    #[test]
    fn release_twice_is_rejected_by_name() {
        // Mutation: the second `--release` accepted, or an error that does not name the flag.
        for command in ["build", "run"] {
            let err = parse(&[command, "--release", "--arch", "riscv64", "--release"]).unwrap_err();
            assert!(err.contains("`--release` given twice"), "{command}: {err}");
        }
    }

    fn release_args(release: bool) -> Vec<std::ffi::OsString> {
        let root = std::path::Path::new("/r");
        super::build_args(root, Arch::Riscv64, Mode::Normal, "h", release)
    }

    #[test]
    fn build_args_hold_release_once_before_the_separator() {
        // Mutation: the flag missing, given twice, or after `--`, where it goes to rustc.
        let args = release_args(true);
        let at: Vec<usize> = (0..args.len())
            .filter(|&i| args[i] == "--release")
            .collect();
        let separator = args.iter().position(|a| a == "--").unwrap();
        assert_eq!(at.len(), 1, "{args:?}");
        assert!(at[0] < separator, "{args:?}");
    }

    #[test]
    fn build_args_hold_no_release_unless_set() {
        // Mutation: the flag always passed, so the dev image is never built.
        let args = release_args(false);
        assert!(!args.iter().any(|a| a == "--release"), "{args:?}");
    }

    #[test]
    fn build_env_drops_the_callers_profile_variables() {
        // Mutation: a `CARGO_PROFILE_*` kept (it changes the booted image's overflow checks or
        // optimization), only the release family dropped, or a prefix too loose.
        let parent = pairs(&[
            ("CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS", "false"),
            ("CARGO_PROFILE_DEV_OPT_LEVEL", "3"),
            ("CARGO_PROFILER", "p"),
        ]);
        let mut got = super::build_env(&parent, Mode::Normal);
        got.sort();
        assert_eq!(
            got,
            pairs(&[("CARGO_PROFILER", "p"), ("RUSTUP_AUTO_INSTALL", "0")])
        );
    }

    #[test]
    fn child_output_escapes_control_characters_but_keeps_lines() {
        // Mutation: raw escape bytes printed, or newlines escaped so diagnostics run together.
        assert_eq!(
            super::escape_control("a\x1b[31mb\r\nc\td"),
            "a\\u{1b}[31mb\\r\nc\td"
        );
    }

    #[test]
    fn qemu_args_are_common_then_the_virt_flags_and_nothing_else() {
        // Mutation: a flag dropped or reordered, COMMON edited, `-smp` or `-bios` missing.
        let got = super::qemu_args(
            &Arch::Riscv64.run_facts().unwrap(),
            std::path::Path::new("/t/k.elf"),
            &uefi(),
        )
        .unwrap();
        let want = common_then(&[
            "-M", "virt", "-smp", "1", "-bios", "default", "-kernel", "/t/k.elf",
        ]);
        assert_eq!(got, want);
    }

    /// The firmware and volume paths the tests pass; the `Kernel` rows must ignore them.
    fn uefi() -> super::Uefi<'static> {
        super::Uefi {
            firmware: std::path::Path::new("/t/fw.fd"),
            volume: std::path::Path::new("/t/esp"),
        }
    }

    /// `COMMON` followed by `tail`.
    fn common_then(tail: &[&str]) -> Vec<String> {
        let mut want: Vec<String> = crate::qemu::COMMON
            .iter()
            .map(ToString::to_string)
            .collect();
        want.extend(tail.iter().map(ToString::to_string));
        want
    }

    #[test]
    fn aarch64_qemu_args_are_common_then_virt_cortex_a72_and_nothing_else() {
        // Mutation: `-cpu` dropped, `gic-version=3` dropped, `-bios default` copied from riscv64,
        // a flag reordered, or COMMON edited.
        let got = super::qemu_args(
            &Arch::Aarch64.run_facts().unwrap(),
            std::path::Path::new("/t/k.elf"),
            &uefi(),
        )
        .unwrap();
        let want = common_then(&[
            "-M",
            "virt,gic-version=3",
            "-cpu",
            "cortex-a72",
            "-smp",
            "1",
            "-kernel",
            "/t/k.elf",
        ]);
        assert_eq!(got, want);
        assert!(!got.iter().any(|a| a == "-bios"), "{got:?}");
    }

    #[test]
    fn qemu_args_exclude_devices_and_host_access() {
        // Mutation: any excluded flag added, or a second `-m`, for any runnable architecture
        // (a check run only for riscv64 would miss aarch64); `-drive` allowed outside the
        // `LimineUefi` row, or `-kernel` added to it.
        let mut checked = 0;
        for arch in Arch::ALL {
            let Some(facts) = arch.run_facts() else {
                continue;
            };
            checked += 1;
            let got = super::qemu_args(&facts, std::path::Path::new("/t/k.elf"), &uefi()).unwrap();
            for bad in [
                "-device", "-accel", "-serial", "-gdb", "-s", "-netdev", "-net", "-virtfs",
                "-fsdev", "-display",
            ] {
                assert!(
                    !got.iter().any(|a| a == bad),
                    "{bad} present for {arch:?}: {got:?}"
                );
            }
            let uefi = facts.boot == crate::targets::Boot::LimineUefi;
            let count = |flag: &str| got.iter().filter(|a| *a == flag).count();
            assert_eq!(count("-drive"), if uefi { 2 } else { 0 }, "{arch:?}");
            assert_eq!(count("-kernel"), usize::from(!uefi), "{arch:?}");
            assert_eq!(
                count("-bios"),
                usize::from(arch == Arch::Riscv64),
                "{arch:?}"
            );
            assert_eq!(count("-m"), 1, "{arch:?}");
        }
        assert_eq!(checked, 3, "the table lost a runnable architecture");
    }

    #[test]
    fn x86_64_qemu_args_are_exactly_the_spec_list() {
        // R3. Mutation: `-cpu`, `-smp` or `-M q35` dropped or reordered, `readonly=on` dropped,
        // `rw:` added to the `fat:` drive, the drives swapped, a firmware path not passed, or any
        // of the excluded flags added.
        let got = super::qemu_args(
            &Arch::X86_64.run_facts().unwrap(),
            std::path::Path::new("/t/k.elf"),
            &uefi(),
        )
        .unwrap();
        let want = common_then(&[
            "-M",
            "q35",
            "-cpu",
            "qemu64",
            "-smp",
            "1",
            "-drive",
            "if=pflash,format=raw,unit=0,readonly=on,file=/t/fw.fd",
            "-drive",
            "format=raw,if=virtio,readonly=on,file=fat:/t/esp",
        ]);
        assert_eq!(got, want);
        for bad in [
            "-bios", "-kernel", "-device", "-accel", "-serial", "-gdb", "-s",
        ] {
            assert!(!got.iter().any(|a| a == bad), "{bad}: {got:?}");
        }
        assert!(!got.iter().any(|a| a.contains("rw:")), "{got:?}");
    }

    #[test]
    fn x86_64_row_is_limine_uefi_and_the_others_boot_a_kernel() {
        // Mutation: the boot kind wrong for a row, or the QEMU binary or machine flags changed.
        let x86 = Arch::X86_64.run_facts().unwrap();
        assert_eq!(x86.boot, crate::targets::Boot::LimineUefi);
        assert_eq!(x86.qemu, "qemu-system-x86_64");
        assert_eq!(
            x86.machine_args,
            ["-M", "q35", "-cpu", "qemu64", "-smp", "1"]
        );
        assert_eq!(x86.load_address, 0xffff_ffff_8020_0000);
        for a in [Arch::Aarch64, Arch::Riscv64] {
            assert_eq!(
                a.run_facts().unwrap().boot,
                crate::targets::Boot::Kernel,
                "{a:?}"
            );
        }
    }

    #[test]
    fn x86_64_marker_prints_its_sixteen_significant_digits_and_the_others_eight() {
        // Mutation: the address not following the row, or a changed prefix.
        let facts = Arch::X86_64.run_facts().unwrap();
        assert_eq!(super::marker(&facts, false), "image at 0xffffffff80200000");
        assert_eq!(super::marker(&facts, true), ": deliberate");
        assert_eq!(
            super::marker(&Arch::Riscv64.run_facts().unwrap(), false).len(),
            "image at 0xffffffc080200000".len()
        );
    }

    #[test]
    fn limine_conf_is_the_spec_text() {
        // Mutation: any line changed (spec 022 section 4.3).
        assert_eq!(
            super::LIMINE_CONF,
            "timeout: 0\n\n/kernel\n    protocol: limine\n    path: boot():/kernel\n"
        );
    }

    /// Every file under `dir`, relative, `/`-separated, sorted.
    fn tree(dir: &std::path::Path) -> Vec<String> {
        fn walk(base: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(base, &path, out);
                } else {
                    let rel = path.strip_prefix(base).unwrap();
                    out.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, dir, &mut out);
        out.sort();
        out
    }

    #[test]
    fn staging_leaves_exactly_the_three_files_and_removes_stale_ones() {
        // R3. Mutation: the directory not cleared first, a file missing, a fourth file written,
        // or the contents not the inputs' (efi, elf) and `LIMINE_CONF`.
        let root = crate::qemu::tests::temp("stage");
        let efi = root.join("in-BOOTX64.EFI");
        let elf = root.join("in-kernel");
        std::fs::write(&efi, b"efi-bytes").unwrap();
        std::fs::write(&elf, b"elf-bytes").unwrap();
        let vol = root.join("out/x86_64-esp");
        std::fs::create_dir_all(vol.join("EFI/OTHER")).unwrap();
        std::fs::write(vol.join("stale"), "x").unwrap();
        std::fs::write(vol.join("EFI/OTHER/old"), "x").unwrap();
        std::fs::create_dir_all(vol.join("EFI/BOOT")).unwrap();
        std::fs::write(vol.join("EFI/BOOT/BOOTIA32.EFI"), "x").unwrap();
        super::stage_volume(&vol, &efi, &elf).unwrap();
        assert_eq!(
            tree(&vol),
            ["EFI/BOOT/BOOTX64.EFI", "EFI/BOOT/limine.conf", "kernel"]
        );
        assert_eq!(
            std::fs::read(vol.join("EFI/BOOT/BOOTX64.EFI")).unwrap(),
            b"efi-bytes"
        );
        assert_eq!(std::fs::read(vol.join("kernel")).unwrap(), b"elf-bytes");
        assert_eq!(
            std::fs::read_to_string(vol.join("EFI/BOOT/limine.conf")).unwrap(),
            super::LIMINE_CONF
        );
        // A second run over a fresh state works too (no directory yet).
        std::fs::remove_dir_all(&vol).unwrap();
        super::stage_volume(&vol, &efi, &elf).unwrap();
        assert_eq!(tree(&vol).len(), 3);
    }

    #[test]
    fn staging_fails_when_an_input_is_missing() {
        // Mutation: a missing input ignored.
        let root = crate::qemu::tests::temp("stage-missing");
        let err = super::stage_volume(&root.join("v"), &root.join("none.efi"), &root.join("k"))
            .unwrap_err();
        assert!(err.contains("none.efi"), "{err}");
    }

    #[test]
    fn volume_and_limine_paths_are_under_target() {
        // R3: `run` writes only under `target/`. Mutation: a path outside `target/`.
        let root = std::path::Path::new("/r");
        assert_eq!(
            super::volume_dir(root, Arch::X86_64),
            std::path::PathBuf::from("/r/target/run/x86_64-esp")
        );
        assert_eq!(
            super::limine_binary(root),
            std::path::PathBuf::from("/r/target/limine/BOOTX64.EFI")
        );
    }

    #[test]
    fn a_missing_limine_binary_or_archive_says_to_run_fetch_limine() {
        // Mutation: the hint dropped, a missing file passing, or the archive not checked.
        let root = crate::qemu::tests::temp("no-limine");
        let err = super::require_limine(&root).unwrap_err();
        assert!(err.contains("`! cargo xtask fetch-limine`"), "{err}");
        let dir = root.join("target/limine");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("BOOTX64.EFI"), b"x").unwrap();
        // The binary alone is not enough: the archive that vouches for it must be there.
        let err = super::require_limine(&root).unwrap_err();
        assert!(err.contains("`! cargo xtask fetch-limine`"), "{err}");
        assert!(err.contains("limine-binary.tar.gz"), "{err}");
        // An archive with the wrong digest fails the same way.
        std::fs::write(dir.join(crate::limine::ARCHIVE), b"not the release").unwrap();
        let err = super::require_limine(&root).unwrap_err();
        assert!(err.contains("`! cargo xtask fetch-limine`"), "{err}");
        assert!(err.contains(crate::limine::LIMINE_SHA256), "{err}");
    }

    #[test]
    fn a_present_binary_with_a_matching_archive_is_accepted() {
        // Mutation: the success path returning Err, or the wrong path.
        let root = crate::qemu::tests::temp("ok-limine");
        let dir = root.join("target/limine");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("BOOTX64.EFI"), b"x").unwrap();
        let archive = dir.join(crate::limine::ARCHIVE);
        std::fs::write(&archive, b"a release").unwrap();
        let digest = crate::refs::digest_of(&archive).unwrap();
        assert_eq!(
            super::require_limine_pinned(&root, &digest),
            Ok(dir.join("BOOTX64.EFI"))
        );
        assert!(super::require_limine_pinned(&root, "0".repeat(64).as_str()).is_err());
    }

    #[test]
    fn the_marker_format_is_the_kernel_banner_format() {
        // Lesson xtask-15. Mutation: either side's format changed alone.
        let banner = include_str!("../../crates/kernel/src/report.rs");
        assert!(banner.contains("image at {image_start:#010x}"));
    }

    #[test]
    fn the_limine_check_escapes_control_characters_in_the_path() {
        // Lesson xtask-10. Mutation: the path printed raw.
        let root = crate::qemu::tests::temp("esc-limine").join("a\u{1b}[31mb");
        let err = super::require_limine(&root).unwrap_err();
        assert!(!err.contains('\u{1b}'), "{err:?}");
        assert!(err.contains("\\u{1b}"), "{err}");
    }

    #[test]
    fn a_comma_or_colon_in_a_uefi_path_is_refused() {
        // QEMU splits `-drive` values on `,` and `fat:` on `:`. Mutation: either character
        // passing, or the check applied to the `Kernel` rows (which ignore both paths).
        let x86 = Arch::X86_64.run_facts().unwrap();
        let k = std::path::Path::new("/t/k.elf");
        for (fw, vol) in [
            ("/t/a,b/fw.fd", "/t/esp"),
            ("/t/a:b/fw.fd", "/t/esp"),
            ("/t/fw.fd", "/t/a,b"),
            ("/t/fw.fd", "/t/a:b"),
        ] {
            let got = super::qemu_args(
                &x86,
                k,
                &super::Uefi {
                    firmware: std::path::Path::new(fw),
                    volume: std::path::Path::new(vol),
                },
            );
            let err = got.unwrap_err();
            assert!(err.contains("`,` or `:`"), "{err}");
        }
        let weird = super::Uefi {
            firmware: std::path::Path::new("/t/a,b\u{1b}"),
            volume: std::path::Path::new("/t/a:b"),
        };
        let err = super::qemu_args(&x86, k, &weird).unwrap_err();
        assert!(!err.contains('\u{1b}'), "{err:?}");
        assert!(super::qemu_args(&Arch::Riscv64.run_facts().unwrap(), k, &weird).is_ok());
    }

    #[test]
    fn the_marker_follows_the_banner_format_not_a_fixed_width() {
        // `{:#010x}` is a minimum width: an address of nine digits prints nine, and a fixed
        // sixteen-digit pad would not match the banner. Mutation: a width rule.
        let mut facts = Arch::X86_64.run_facts().unwrap();
        facts.load_address = 0x8_0000_0000;
        assert_eq!(super::marker(&facts, false), "image at 0x800000000");
        facts.load_address = 0x1000;
        assert_eq!(super::marker(&facts, false), "image at 0x00001000");
    }

    #[test]
    fn aarch64_marker_names_its_load_address() {
        // Mutation: the riscv64 address, or the marker built from a constant.
        let facts = Arch::Aarch64.run_facts().unwrap();
        assert_eq!(super::marker(&facts, false), "image at 0xffff000040200000");
        assert_eq!(super::marker(&facts, true), ": deliberate");
    }

    #[test]
    fn load_address_equals_the_link_script_origin() {
        // Mutation: a wrong `load_address` in the table, or a link script moved without it. The
        // address is the first `. = 0x...;` line of the script.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut checked = 0;
        for arch in Arch::ALL {
            let Some(facts) = arch.run_facts() else {
                continue;
            };
            checked += 1;
            let path = super::script_path(&root, arch);
            let text = std::fs::read_to_string(&path).unwrap();
            let origin = text
                .lines()
                .filter_map(|l| l.trim().strip_prefix(". = 0x"))
                .find_map(|rest| {
                    let hex = rest.trim_end().strip_suffix(';')?;
                    u64::from_str_radix(hex, 16).ok()
                })
                .unwrap_or_else(|| panic!("no `. = 0x...;` in {}", path.display()));
            assert_eq!(origin, facts.load_address, "{arch:?}");
        }
        assert_eq!(checked, 3, "the table lost a runnable architecture");
    }

    /// A link script cannot read a Rust constant, so its offset and load address are copies
    /// (xtask-15). A drift would show only as a silent boot timeout.
    #[test]
    fn link_script_offset_and_load_address_equal_the_layout() {
        let layout = include_str!("../../crates/kernel/src/mem/layout.rs");
        let hex = |text: &str, prefix: &str, end: char| -> u64 {
            let digits = text
                .lines()
                .find_map(|l| l.trim().strip_prefix(prefix)?.split_once(end))
                .unwrap_or_else(|| panic!("no `{prefix}..{end}`"))
                .0;
            u64::from_str_radix(&digits.replace('_', ""), 16).unwrap()
        };
        let riscv = layout
            .split_once("pub const RISCV64: Layout = Layout {")
            .expect("no `RISCV64` layout in layout.rs")
            .1;
        let aarch64_offset = hex(layout, "pub const KERNEL_OFFSET: u64 = 0x", ';');
        let aarch64_ram = hex(layout, "pub const RAM_BASE: u64 = 0x", ';');
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for (arch, offset, load) in [
            // The image is loaded where the core's RAM starts, above OpenSBI.
            (
                Arch::Riscv64,
                hex(riscv, "offset: 0x", ','),
                hex(riscv, "mapped_from: 0x", ','),
            ),
            // The image is loaded 2 MiB into RAM, above the device tree (spec 049 section 4.1).
            (Arch::Aarch64, aarch64_offset, aarch64_ram + 0x20_0000),
        ] {
            let text = std::fs::read_to_string(super::script_path(&root, arch)).unwrap();
            assert_eq!(hex(&text, "KERNEL_OFFSET = 0x", ';'), offset, "{arch:?}");
            let facts = arch.run_facts().unwrap();
            assert_eq!(hex(&text, ". = 0x", ';'), facts.load_address, "{arch:?}");
            assert_eq!(facts.load_address, offset + load, "{arch:?}");
        }
    }

    #[test]
    fn marker_depends_on_panic() {
        // Mutation: the two strings swapped, or the same for both.
        let facts = Arch::Riscv64.run_facts().unwrap();
        assert_eq!(super::marker(&facts, false), "image at 0xffffffc080200000");
        assert_eq!(super::marker(&facts, true), ": deliberate");
    }

    #[test]
    fn panic_location_accepts_a_full_report() {
        // Mutation: always false, or the file name required to be `main.rs`.
        assert!(super::panic_location_ok(
            "x\npanicked at crates/kernel-image/src/boot.rs:12:5: deliberate\n"
        ));
    }

    #[test]
    fn panic_location_rejects_malformed_reports() {
        // Mutations: marker only, other directory, missing `:` after the digits, no digits,
        // non-`.rs` file, always true.
        for bad in [
            "panicked at crates/kernel-image/src/: deliberate",
            "panicked at crates/kernel-image/src/boot.rs: deliberate",
            "panicked at crates/kernel/src/boot.rs:12:5: deliberate",
            "panicked at crates/kernel-image/src/boot.rs:12 deliberate",
            "panicked at crates/kernel-image/src/boot.rs:x:5: deliberate",
            "panicked at crates/kernel-image/src/boot.c:12:5: deliberate",
            "panicked at crates/kernel-image/src/.rs:12:5: deliberate",
            "",
        ] {
            assert!(!super::panic_location_ok(bad), "{bad}");
        }
    }

    #[test]
    fn location_outcome_only_checks_in_panic_mode() {
        // Mutation: checked when not panicking, never checked, or the log not escaped.
        assert_eq!(super::location_outcome(false, "no location"), Ok(()));
        let err = super::location_outcome(true, "oops\x1b: deliberate").unwrap_err();
        assert!(err.contains("\\u{1b}") && !err.contains('\x1b'), "{err}");
        assert_eq!(
            super::location_outcome(
                true,
                "panicked at crates/kernel-image/src/a.rs:1:2: deliberate"
            ),
            Ok(())
        );
    }

    #[test]
    fn deadline_is_twenty_seconds() {
        // Mutation: another value (spec 020 R7).
        assert_eq!(super::DEADLINE, std::time::Duration::from_secs(20));
    }

    #[test]
    fn log_path_is_under_target_run() {
        // Mutation: written outside `target/`, or named by the triple.
        assert_eq!(
            super::log_path(std::path::Path::new("/r"), Arch::Riscv64),
            std::path::PathBuf::from("/r/target/run/riscv64.log")
        );
    }

    const BANNER: &str = "image at 0xffffffc080200000";

    #[test]
    fn pass_line_matches_the_demo() {
        // The kernel prints the line this file waits for; the two must stay equal.
        let demo = include_str!("../../crates/kernel/src/cap/demo.rs");
        let facts = Arch::Riscv64.run_facts().unwrap();
        let markers = super::wait_markers(&facts, Mode::Normal);
        assert!(demo.contains(&format!("\"{}\"", markers[0])));
        assert!(demo.contains(&format!("\"{}", markers[1])));
    }

    #[test]
    fn normal_wait_markers_are_the_cap_lines() {
        let facts = Arch::Riscv64.run_facts().unwrap();
        assert_eq!(
            super::wait_markers(&facts, Mode::Normal),
            [
                "cap: all checks passed",
                "cap: FAIL",
                "trap: stopped\n",
                "trap: nested\n",
                "mm: stopped\n"
            ]
        );
        assert_eq!(
            super::wait_markers(&facts, Mode::Panic),
            [
                ": deliberate",
                "trap: stopped\n",
                "trap: nested\n",
                "mm: stopped\n"
            ]
        );
    }

    #[test]
    fn verdict_passes_with_banner_and_cap_pass() {
        let log = format!("{BANNER}\ncap: all checks passed\n");
        assert_eq!(super::verdict(Ok(Some(0)), false, BANNER, &log), Ok(()));
    }

    #[test]
    fn verdict_fails_without_the_banner() {
        let err =
            super::verdict(Ok(Some(0)), false, BANNER, "cap: all checks passed\n").unwrap_err();
        assert!(err.contains(BANNER), "{err}");
    }

    #[test]
    fn verdict_fails_on_cap_fail() {
        let log = format!("{BANNER}\ncap: FAIL 3\n");
        let err = super::verdict(Ok(Some(1)), false, BANNER, &log).unwrap_err();
        assert!(err.contains("cap: FAIL"), "{err}");
    }

    #[test]
    fn verdict_fails_when_the_cap_line_never_came() {
        let err = super::verdict(Ok(None), false, BANNER, BANNER).unwrap_err();
        assert!(err.contains("did not appear"), "{err}");
    }

    #[test]
    fn verdict_panic_path_needs_no_banner_or_cap_line() {
        let log = "panicked at crates/kernel-image/src/boot.rs:1:2: deliberate\n";
        assert_eq!(super::verdict(Ok(Some(0)), true, BANNER, log), Ok(()));
    }

    #[test]
    fn outcome_marker_seen_is_success() {
        // Mutation: success turned into an error.
        assert_eq!(super::outcome(Ok(true), "whatever"), Ok(()));
    }

    #[test]
    fn outcome_timeout_carries_the_last_ten_lines_escaped() {
        // Mutation: all lines kept, fewer than ten, the first ten kept, no escaping, or no
        // mention of the deadline.
        let log = (1..=12).fold(String::new(), |acc, i| acc + &format!("line{i}\x1b\n"));
        let err = super::outcome(Ok(false), &log).unwrap_err();
        assert!(!err.contains("line2\\"), "{err}");
        assert!(err.contains("line3"), "{err}");
        assert!(err.contains("line12"), "{err}");
        assert!(err.contains("\\u{1b}"), "{err}");
        assert!(!err.contains('\x1b'), "{err}");
        assert!(err.contains("20"), "{err}");
    }

    #[test]
    fn outcome_runner_error_passes_through() {
        // Mutation: the error replaced by a generic message, or turned into success.
        let err =
            super::outcome(Err("cannot start `qemu-system-riscv64`: x".into()), "").unwrap_err();
        assert!(
            err.contains("cannot start `qemu-system-riscv64`: x"),
            "{err}"
        );
        assert!(
            err.contains("install QEMU (macOS: `brew install qemu`)"),
            "{err}"
        );
    }

    const REPORT_OK: &str = "trap: riscv64 load page fault cause=0x000000000000000d \
pc=0xffffffc080201234 addr=0x0000000008000000";

    fn fault_log(report: &str) -> String {
        format!(
            "{BANNER}\ncap: all checks passed\nfault test: trigger at 0xffffffc080201234\n{report}\n  ra=0x0\ntrap: stopped\n"
        )
    }

    fn fault_verdict(found: Result<Option<usize>, String>, log: &str) -> Result<(), String> {
        let facts = Arch::Riscv64.run_facts().unwrap();
        super::fault_verdict(found, &facts, "riscv64", BANNER, log)
    }

    #[test]
    fn fault_flag_parses_in_either_order_and_only_for_run() {
        let want = Ok(Command::Run {
            arch: Arch::Riscv64,
            mode: Mode::Fault,
            repeat: None,
            release: false,
        });
        assert_eq!(parse(&["run", "--arch", "riscv64", "--fault"]), want);
        assert_eq!(parse(&["run", "--fault", "--arch", "riscv64"]), want);
        for bad in [
            &["build", "--arch", "riscv64", "--fault"][..],
            &["run", "--arch", "riscv64", "--fault", "--panic"],
            &["run", "--panic", "--arch", "riscv64", "--fault"],
            &["run", "--arch", "riscv64", "--fault", "--fault"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn build_args_never_pass_features() {
        // The scenario goes in `BOOT_SCENARIO`, not in a Cargo feature (spec 045 R2, R5).
        for mode in ALL_MODES {
            let args =
                super::build_args(std::path::Path::new("/r"), Arch::Riscv64, mode, "h", false);
            assert!(
                !args.iter().any(|a| a.to_string_lossy().contains("feature")),
                "{mode:?}: {args:?}"
            );
        }
    }

    #[test]
    fn expected_fault_per_architecture() {
        // Measured in plan step 4 of chunk 032.
        let want = [
            (Arch::Riscv64, "load page fault", true),
            (Arch::Aarch64, "data abort current", true),
            (Arch::X86_64, "page fault", true),
        ];
        for (arch, cause, addr) in want {
            let facts = arch.run_facts().unwrap();
            assert_eq!(
                (facts.fault_cause, facts.fault_addr),
                (cause, addr),
                "{arch:?}"
            );
        }
    }

    #[test]
    fn every_fault_cause_name_is_a_literal_in_the_kernel_trap_table() {
        // The names are copies (`deny.toml` bans xtask from depending on `kernel`); lesson
        // xtask-15: a test reads the file that prints them.
        let src = include_str!("../../crates/kernel/src/trap.rs");
        for arch in Arch::ALL {
            let facts = arch.run_facts().unwrap();
            assert!(
                src.contains(&format!("\"{}\"", facts.fault_cause)),
                "{arch:?}: {}",
                facts.fault_cause
            );
        }
        // The unlisted aarch64 class is `other ec`, not `other ec 0x..`.
        assert!(src.contains("\"other ec\""));
    }

    #[test]
    fn the_hext_cause_is_a_literal_in_the_kernel_trap_table() {
        let src = include_str!("../../crates/kernel/src/trap.rs");
        let cause = Arch::Riscv64.run_facts().unwrap().hext_cause.unwrap();
        // The verdict wants cause code 2; the name must be the riscv64 table's arm for 2.
        assert!(src.contains(&format!("2 => \"{cause}\",")), "{cause}");
    }

    #[test]
    fn fault_wait_markers_end_on_stopped_fail_or_nested() {
        let facts = Arch::Riscv64.run_facts().unwrap();
        assert_eq!(
            super::wait_markers(&facts, Mode::Fault),
            [
                "trap: stopped",
                "cap: FAIL",
                "trap: nested",
                "mm: stopped\n"
            ]
        );
    }

    #[test]
    fn plain_and_panic_runs_fail_on_a_finished_trap_report() {
        let log = format!("{BANNER}\ntrap: riscv64 illegal instruction cause=0x2\n");
        for (found, panic) in [(2, false), (3, false), (1, true), (2, true)] {
            let err = super::verdict(Ok(Some(found)), panic, BANNER, &log).unwrap_err();
            assert!(
                err.contains("trap: riscv64 illegal instruction cause=0x2"),
                "{err}"
            );
        }
    }

    /// Yields one line per `read`, as a serial port delivers a report in pieces.
    struct Lines(std::collections::VecDeque<Vec<u8>>);

    impl std::io::Read for Lines {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let Some(line) = self.0.pop_front() else {
                return Ok(0);
            };
            buf[..line.len()].copy_from_slice(&line);
            Ok(line.len())
        }
    }

    /// Feeds `text` to `wait_for_any` with the markers of `mode`; returns the index found and the
    /// log it left.
    fn wait_over(mode: Mode, text: &str) -> (Option<usize>, String) {
        wait_over_on(Arch::Riscv64, mode, text)
    }

    fn wait_over_on(arch: Arch, mode: Mode, text: &str) -> (Option<usize>, String) {
        let facts = arch.run_facts().unwrap();
        let markers = super::wait_markers(&facts, mode);
        let wanted: Vec<&str> = markers.iter().map(String::as_str).collect();
        let path = std::env::temp_dir().join(format!(
            "xtask-image-wait-{}-{:?}-{}.log",
            std::process::id(),
            mode,
            text.len()
        ));
        let found = crate::qemu::wait_for_any(
            Lines(
                text.split_inclusive('\n')
                    .map(|l| l.as_bytes().to_vec())
                    .collect(),
            ),
            &wanted,
            std::time::Duration::from_secs(5),
            std::fs::File::create(&path).unwrap(),
        )
        .unwrap();
        let log = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        (found, log)
    }

    #[test]
    fn the_wait_for_an_unexpected_trap_ends_on_the_last_report_line() {
        // The report is the first output (no leading newline), as in a trap before the banner.
        let report = "trap: riscv64 illegal instruction cause=0x0000000000000002 \
                      pc=0x0000000080201234 addr=none\n  ra=0x0\ntrap: stopped\n";
        for mode in [Mode::Normal, Mode::Panic] {
            let (found, log) = wait_over(mode, &format!("{report}after\n"));
            assert!(found.is_some(), "{mode:?}");
            assert!(log.contains("cause=0x0000000000000002"), "{mode:?}: {log}");
            assert!(log.contains("pc=0x0000000080201234"), "{mode:?}: {log}");
            assert!(log.contains("trap: stopped\n"), "{mode:?}: {log}");
        }
        let (found, log) = wait_over(Mode::Normal, &format!("{BANNER}\ntrap: nested\nafter"));
        assert_eq!(found, Some(3));
        assert!(log.ends_with("trap: nested\n"), "{log}");
    }

    #[test]
    fn fault_verdict_passes_a_matching_report() {
        assert_eq!(fault_verdict(Ok(Some(0)), &fault_log(REPORT_OK)), Ok(()));
    }

    #[test]
    fn fault_verdict_rejects_each_wrong_report() {
        let cases = [
            (
                "wrong cause",
                REPORT_OK.replace("load page fault", "store page fault"),
                "the report names `store page fault`",
            ),
            (
                "wrong pc",
                REPORT_OK.replace("pc=0xffffffc080201234", "pc=0xffffffc080201238"),
                "the report's pc is",
            ),
            (
                "addr none",
                REPORT_OK.replace("addr=0x0000000008000000", "addr=none"),
                "the report's addr is",
            ),
            (
                "no addr field",
                REPORT_OK.replace(" addr=0x0000000008000000", ""),
                "the report's addr is None",
            ),
            (
                "no cause",
                REPORT_OK.replace(" cause=0x000000000000000d", ""),
                "no `cause=`",
            ),
            (
                "wrong arch",
                REPORT_OK.replace("riscv64", "aarch64"),
                "no `trap: riscv64 ...` report line",
            ),
        ];
        for (what, report, want) in cases {
            let err = fault_verdict(Ok(Some(0)), &fault_log(&report)).unwrap_err();
            assert!(err.contains(want), "{what}: {err}");
        }
    }

    #[test]
    fn fault_verdict_escapes_a_control_character_in_the_cause() {
        let report = REPORT_OK.replace("load page fault", "load\x1b[31m fault");
        let err = fault_verdict(Ok(Some(0)), &fault_log(&report)).unwrap_err();
        assert!(!err.contains('\x1b'), "{err}");
        assert!(err.contains("\\u{1b}"), "{err}");
    }

    #[test]
    fn fault_verdict_rejects_missing_pieces() {
        let good = fault_log(REPORT_OK);
        let before = format!(
            "{BANNER}\ncap: all checks passed\n{REPORT_OK}\nfault test: trigger at 0xffffffc080201234\n\
             trap: stopped\n"
        );
        for (what, log, want) in [
            ("no banner", good.replace(BANNER, "x"), "banner marker"),
            (
                "no cap line",
                good.replace("cap: all checks passed", "x"),
                "`cap: all checks passed` is missing",
            ),
            (
                "no trigger",
                good.replace("fault test: trigger at", "x"),
                "trigger at 0x<a>` line is missing",
            ),
            (
                "no hex address",
                good.replace("trigger at 0xffffffc080201234", "trigger at soon"),
                "the trigger line has no hex address",
            ),
            (
                "no report",
                good.replace("trap: riscv64", "x"),
                "report line after the trigger",
            ),
            (
                "report only before the trigger",
                before,
                "report line after the trigger",
            ),
        ] {
            let err = fault_verdict(Ok(Some(0)), &log).unwrap_err();
            assert!(err.contains(want), "{what}: {err}");
        }
    }

    #[test]
    fn fault_verdict_reports_cap_fail_nested_and_timeout() {
        let log = fault_log(REPORT_OK);
        let err = fault_verdict(Ok(Some(1)), &log).unwrap_err();
        assert!(err.contains("cap: FAIL"), "{err}");
        let err = fault_verdict(Ok(Some(2)), &log).unwrap_err();
        assert!(err.contains("trap: nested"), "{err}");
        let err = fault_verdict(Ok(None), &log).unwrap_err();
        assert!(err.contains("did not appear"), "{err}");
    }

    const X86_BANNER: &str = "image at 0xffffffff80200000";
    const PAGING_OK: &str = "mm: arena phys=0x0000000001a00000 frames=255\n\
        mm: tables switched cr3=0x0000000001a00000\n\
        mm: user page 0x0000000040000000 -> 0x0000000001aff000 read back 0xa5a5a5a5a5a5a5a5\n\
        mm: refused 0xffff800000000000 UpperHalf\n\
        mm: all checks passed\n";

    fn paging_log(mm: &str) -> String {
        format!("{X86_BANNER}\ncap: all checks passed\n{mm}")
    }

    fn paging_verdict(found: Result<Option<usize>, String>, log: &str) -> Result<(), String> {
        super::paging_verdict(found, Paging::X86_64, X86_BANNER, log)
    }

    #[test]
    fn paging_flag_parses_for_run_on_all_three_architectures() {
        for arch in Arch::ALL {
            let want = Ok(Command::Run {
                arch,
                mode: Mode::Paging,
                repeat: None,
                release: false,
            });
            assert_eq!(parse(&["run", "--arch", arch.name(), "--paging"]), want);
            assert_eq!(parse(&["run", "--paging", "--arch", arch.name()]), want);
        }
        for bad in [
            &["build", "--arch", "x86_64", "--paging"][..],
            &["build", "--arch", "aarch64", "--paging"],
            &["build", "--arch", "riscv64", "--paging"],
            &["run", "--arch", "x86_64", "--paging", "--panic"],
            &["run", "--arch", "x86_64", "--fault", "--paging"],
            &["run", "--arch", "x86_64", "--paging", "--paging"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn paging_wait_markers_are_whole_lines() {
        let facts = Arch::X86_64.run_facts().unwrap();
        assert_eq!(
            super::wait_markers(&facts, Mode::Paging),
            [
                "mm: all checks passed\n",
                "mm: stopped\n",
                "trap: stopped\n",
                "trap: nested\n"
            ]
        );
    }

    #[test]
    fn paging_markers_are_the_literals_the_kernel_prints() {
        let src = include_str!("../../crates/kernel-image/src/boot/paging_checks.rs");
        for needle in [
            PAGING_SWITCHED,
            PAGING_USER,
            PAGING_REFUSED,
            PAGING_PASS,
            PAGING_FAIL,
            PAGING_STOPPED.trim_end(),
            // The width every address and value is printed with.
            "{:#018x}",
            "{upper:#018x}",
            "{read:#018x}",
        ] {
            assert!(src.contains(needle), "paging_checks.rs lacks `{needle}`");
        }
        // The test value, written with the underscores Rust source uses.
        let hex = format!("{PAGING_VALUE:016x}");
        let grouped: Vec<&str> = (0..4).map(|i| &hex[i * 4..i * 4 + 4]).collect();
        let literal = format!("0x{}", grouped.join("_"));
        assert!(src.contains(&literal), "paging_checks.rs lacks `{literal}`");
    }

    /// Every literal the aarch64 verdict copies is one the kernel prints (xtask-15).
    #[test]
    fn aarch64_paging_markers_are_the_literals_the_kernel_prints() {
        let src = include_str!("../../crates/kernel-image/src/boot/paging_checks_high.rs");
        for needle in [
            "\"mm: arena phys={arena_phys:#018x} frames={FRAMES}\"",
            "\"mm: tables switched ttbr1={:#018x}\"",
            "\"mm: direct map {virt:#018x} read back {read:#018x}\"",
            "\"mm: guard page {guard:#018x} unmapped\"",
            "\"mm: user page {TEST_PAGE:#018x} -> {data:#018x} read back {read:#018x}\"",
            "\"mm: refused {upper:#018x} UpperHalf\"",
            "\"mm: refused {table:#018x} TableFrame\"",
            "\"mm: refused {data:#018x} NotUser\"",
            "\"mm: refused {UART_PHYS:#018x} NotRam\"",
            "\"mm: refused {first:#018x} ImageFrame user=true w={write} x={execute}\"",
            "\"mm: all checks passed\"",
            "\"mm: FAIL {what}\"",
            "\"mm: stopped\"",
            "0xa5a5_a5a5_a5a5_a5a5",
        ] {
            assert!(
                src.contains(needle),
                "paging_checks_high.rs lacks `{needle}`"
            );
        }
    }

    #[test]
    fn paging_verdict_passes_a_full_log() {
        assert_eq!(paging_verdict(Ok(Some(0)), &paging_log(PAGING_OK)), Ok(()));
    }

    #[test]
    fn paging_verdict_rejects_each_bad_log() {
        for (why, log) in [
            (
                "read back",
                paging_log(&PAGING_OK.replace(
                    "read back 0xa5a5a5a5a5a5a5a5",
                    "read back 0xa5a5a5a5a5a5a5a4",
                )),
            ),
            (
                "read back",
                paging_log(&PAGING_OK.replace(" read back 0xa5a5a5a5a5a5a5a5", "")),
            ),
            (
                "UpperHalf",
                paging_log(&PAGING_OK.replace("UpperHalf", "Misaligned")),
            ),
            (
                "UpperHalf",
                paging_log(&PAGING_OK.replace("mm: refused 0xffff800000000000 UpperHalf\n", "")),
            ),
            (
                "tables switched",
                paging_log(&PAGING_OK.replace("mm: tables switched cr3=0x0000000001a00000\n", "")),
            ),
            (
                "all checks passed",
                paging_log(&PAGING_OK.replace("mm: all checks passed\n", "")),
            ),
            (
                "all checks passed",
                paging_log(
                    &PAGING_OK.replace("mm: all checks passed\n", "mm: all checks passed twice\n"),
                ),
            ),
            (
                "banner",
                PAGING_OK.replace("mm: arena", "cap: all checks passed\nmm: arena"),
            ),
            (
                "cap: all checks passed",
                format!("{X86_BANNER}\n{PAGING_OK}"),
            ),
            // The lines out of order: the refusal before the switch.
            (
                "UpperHalf",
                paging_log(
                    "mm: refused 0xffff800000000000 UpperHalf\nmm: tables switched cr3=0x1\n\
                     mm: user page 0x0000000040000000 -> 0x0000000001aff000 read back 0xa5a5a5a5a5a5a5a5\nmm: all checks passed\n",
                ),
            ),
        ] {
            let err = paging_verdict(Ok(Some(0)), &log).unwrap_err();
            assert!(err.contains(why), "{why}: {err}");
        }
    }

    #[test]
    fn paging_verdict_reports_fail_trap_nested_and_timeout() {
        let log = paging_log("mm: FAIL read back differs\nmm: stopped\n");
        let err = paging_verdict(Ok(Some(1)), &log).unwrap_err();
        assert!(err.contains("mm: FAIL read back differs"), "{err}");
        // A failure line fails the run even when the pass line was found.
        let log = paging_log(&format!("mm: FAIL late\n{PAGING_OK}"));
        let err = paging_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("mm: FAIL late"), "{err}");
        let log = paging_log("trap: x86_64 page fault cause=0x0e cr2=0x0\ntrap: stopped\n");
        let err = paging_verdict(Ok(Some(2)), &log).unwrap_err();
        assert!(err.contains("trap: x86_64 page fault"), "{err}");
        let err = paging_verdict(Ok(Some(3)), &log).unwrap_err();
        assert!(err.contains("trap"), "{err}");
        let err = paging_verdict(Ok(None), &paging_log("")).unwrap_err();
        assert!(err.contains("did not appear"), "{err}");
    }

    /// The banner of an aarch64 run.
    const A64_BANNER: &str = "image at 0xffff000040200000";
    /// A passing aarch64 `--paging` log (spec 049 section 3), one line per element.
    const A64_PAGING: [&str; 15] = [
        "mm: arena phys=0x000000004021a000 frames=255",
        "mm: tables switched ttbr1=0x000000004021a000",
        "mm: direct map 0xffff00004ffff000 read back 0xa5a5a5a5a5a5a5a5",
        "mm: guard page 0xffff000040215000 unmapped",
        "mm: user page 0x0000000040000000 -> 0x0000000040319000 read back 0xa5a5a5a5a5a5a5a5",
        "mm: refused 0xffff000000000000 UpperHalf",
        "mm: refused 0x000000004021a000 TableFrame",
        "mm: refused 0x000000004021f000 TableFrame",
        "mm: refused 0x0000000040319000 NotUser",
        "mm: refused 0x0000000009000000 NotRam",
        "mm: refused 0x0000000040200000 ImageFrame user=true w=false x=false",
        "mm: refused 0x0000000040200000 ImageFrame user=true w=true x=false",
        "mm: refused 0x0000000040200000 ImageFrame user=true w=false x=true",
        "mm: refused 0x0000000040200000 ImageFrame user=true w=true x=true",
        "mm: all checks passed",
    ];

    fn a64_paging_log(lines: &[&str]) -> String {
        format!(
            "{A64_BANNER}\ncap: all checks passed\n{}\n",
            lines.join("\n")
        )
    }

    fn a64_paging_verdict(log: &str) -> Result<(), String> {
        super::paging_verdict(Ok(Some(0)), Paging::Aarch64, A64_BANNER, log)
    }

    #[test]
    fn paging_verdict_passes_a_full_aarch64_log() {
        assert_eq!(a64_paging_verdict(&a64_paging_log(&A64_PAGING)), Ok(()));
    }

    #[test]
    fn paging_verdict_rejects_an_aarch64_log_with_any_line_removed() {
        for (gone, line) in A64_PAGING.iter().enumerate() {
            let mut lines = A64_PAGING.to_vec();
            lines.remove(gone);
            let log = a64_paging_log(&lines);
            assert!(a64_paging_verdict(&log).is_err(), "passed without `{line}`");
        }
    }

    #[test]
    fn paging_verdict_rejects_an_altered_aarch64_line() {
        for (index, from, to) in [
            (0, "frames=255", "frames=254"),
            (1, "ttbr1", "cr3"),
            (2, "a5a5a5a5a5a5a5a5", "a5a5a5a5a5a5a5a4"),
            (3, " unmapped", " mapped"),
            (4, "a5a5a5a5a5a5a5a5", "0000000000000000"),
            (5, "UpperHalf", "NotUser"),
            (8, "NotUser", "ImageFrame"),
            (9, "NotRam", "ImageFrame"),
            // Another page than the UART's.
            (9, "0x0000000009000000", "0x0000000009001000"),
            (10, "w=false x=false", "w=false x=false ok"),
            (14, "passed", "passed twice"),
        ] {
            let changed = A64_PAGING[index].replace(from, to);
            let mut lines = A64_PAGING;
            lines[index] = &changed;
            let log = a64_paging_log(&lines);
            assert!(a64_paging_verdict(&log).is_err(), "passed with `{changed}`");
        }
    }

    // `--entry` (spec 036 R8). The line texts are copies of `kernel::call`'s `LINE_*` constants
    // and of the two formats it writes (`deny.toml` bans xtask from depending on `kernel`); a
    // test below reads the file that prints them (lesson xtask-15).
    const ENTRY_OK: &str = "entry: user mode pc=0x0000000080210000 sp=0x0000000080220000\n\
        entry: call 0x7e570001 args ok regs ok pc ok\n\
        entry: guest verdict pass\n\
        entry: all checks passed\n\
        entry: stopped\n";

    fn entry_log(entry: &str) -> String {
        format!("{BANNER}\ncap: all checks passed\n{entry}")
    }

    fn entry_verdict(found: Result<Option<usize>, String>, log: &str) -> Result<(), String> {
        super::entry_verdict(found, BANNER, log)
    }

    #[test]
    fn entry_flag_parses_for_run_on_the_two_architectures() {
        for arch in [Arch::Riscv64, Arch::Aarch64] {
            let want = Ok(Command::Run {
                arch,
                mode: Mode::Entry,
                repeat: None,
                release: false,
            });
            assert_eq!(parse(&["run", "--arch", arch.name(), "--entry"]), want);
            assert_eq!(parse(&["run", "--entry", "--arch", arch.name()]), want);
        }
        for bad in [
            &["build", "--arch", "riscv64", "--entry"][..],
            &["run", "--arch", "riscv64", "--entry", "--entry"],
            &["run", "--arch", "riscv64", "--entry", "--panic"],
            &["run", "--arch", "riscv64", "--fault", "--entry"],
            &["run", "--arch", "aarch64", "--paging", "--entry"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn entry_is_accepted_on_all_three_architectures() {
        for arch in Arch::ALL {
            assert_eq!(
                parse(&["run", "--arch", arch.name(), "--entry"]),
                Ok(Command::Run {
                    arch,
                    mode: Mode::Entry,
                    repeat: None,
                    release: false,
                }),
                "{arch:?}"
            );
        }
        // Every run ends in the user program's fault report.
        for arch in Arch::ALL {
            assert!(
                arch.run_facts().unwrap().entry_ends_in_fault.is_some(),
                "{arch:?}"
            );
        }
    }

    /// A table-build failure ends the wait of each of `modes` on `arch` and fails the run.
    fn assert_a_table_build_failure_fails(arch: Arch, modes: &[Mode]) {
        let text = "mm: FAIL no arena\nmm: stopped\nafter\n";
        let facts = arch.run_facts().unwrap();
        for &mode in modes {
            let (found, log) = wait_over_on(arch, mode, text);
            assert!(!log.contains("after"), "{mode:?}: {log}");
            let err = super::judge(arch, mode, &facts, BANNER, Ok(found), &log).unwrap_err();
            assert!(
                err.starts_with("the kernel reported `mm: FAIL no arena`"),
                "{mode:?}: {err}"
            );
        }
    }

    #[test]
    fn riscv64_boots_that_are_not_paging_fail_on_a_table_build_failure() {
        // riscv64 builds its final tables in every scenario too (spec 050 section 4.3).
        assert_a_table_build_failure_fails(
            Arch::Riscv64,
            &[
                Mode::Normal,
                Mode::Panic,
                Mode::Fault,
                Mode::Entry,
                Mode::Hext { no_h: false },
                Mode::Hext { no_h: true },
            ],
        );
    }

    /// The banner of a riscv64 run.
    const RV_BANNER: &str = "image at 0xffffffc080200000";
    /// A passing riscv64 `--paging` log (spec 050 section 3), one line per element.
    const RV_PAGING: [&str; 17] = [
        "mm: arena phys=0x000000008021a000 frames=255",
        "mm: tables switched satp=0x800000000008021a",
        "mm: direct map 0xffffffc08ffff000 read back 0xa5a5a5a5a5a5a5a5",
        "mm: guard page 0xffffffc080215000 unmapped",
        "mm: user page 0x0000000040000000 -> 0x0000000080319000",
        "mm: refused 0xffffffc000000000 UpperHalf",
        "mm: refused 0x000000008021a000 TableFrame",
        "mm: refused 0x000000008021f000 TableFrame",
        "mm: refused 0x0000000080319000 NotUser",
        "mm: refused 0x0000000010000000 NotRam",
        "mm: refused 0x0000000080000000 NotRam",
        "mm: refused 0x0000000080200000 ImageFrame user=true w=false x=false",
        "mm: refused 0x0000000080200000 ImageFrame user=true w=true x=false",
        "mm: refused 0x0000000080200000 ImageFrame user=true w=false x=true",
        "mm: refused 0x0000000080200000 ImageFrame user=true w=true x=true",
        "mm: sstatus SUM clear",
        "mm: all checks passed",
    ];

    fn rv_paging_verdict(lines: &[&str]) -> Result<(), String> {
        let log = format!(
            "{RV_BANNER}\ncap: all checks passed\n{}\n",
            lines.join("\n")
        );
        super::paging_verdict(Ok(Some(0)), Paging::Riscv64, RV_BANNER, &log)
    }

    #[test]
    fn paging_verdict_passes_a_full_riscv64_log() {
        assert_eq!(rv_paging_verdict(&RV_PAGING), Ok(()));
    }

    #[test]
    fn paging_verdict_rejects_a_riscv64_log_with_any_line_removed() {
        for (gone, line) in RV_PAGING.iter().enumerate() {
            let mut lines = RV_PAGING.to_vec();
            lines.remove(gone);
            assert!(
                rv_paging_verdict(&lines).is_err(),
                "passed without `{line}`"
            );
        }
    }

    #[test]
    fn paging_verdict_rejects_an_altered_riscv64_line() {
        for (index, from, to) in [
            (0, "frames=255", "frames=254"),
            (1, "satp", "ttbr1"),
            // Another mode than Sv39.
            (1, "0x8", "0x0"),
            (
                4,
                "0x0000000080319000",
                "0x0000000080319000 read back 0xa5a5a5a5a5a5a5a5",
            ),
            (9, "0x0000000010000000", "0x0000000009000000"),
            (10, "0x0000000080000000", "0x0000000080001000"),
            (10, "NotRam", "ImageFrame"),
            (15, "clear", "set"),
            (16, "passed", "passed twice"),
        ] {
            let changed = RV_PAGING[index].replace(from, to);
            let mut lines = RV_PAGING;
            lines[index] = &changed;
            assert!(
                rv_paging_verdict(&lines).is_err(),
                "passed with `{changed}`"
            );
        }
    }

    /// The root is the arena's first frame, so `satp` must hold the arena line's page number:
    /// the early tables have the same mode and another root.
    #[test]
    fn paging_verdict_rejects_a_satp_that_is_not_the_arena_root() {
        for satp in ["0x800000000008021b", "0x8000000000080200"] {
            let line = format!("mm: tables switched satp={satp}");
            let mut lines = RV_PAGING;
            lines[1] = &line;
            assert!(rv_paging_verdict(&lines).is_err(), "passed with `{line}`");
        }
    }

    /// Every riscv64 literal the verdict copies is one the kernel prints (xtask-15).
    #[test]
    fn riscv64_paging_markers_are_the_literals_the_kernel_prints() {
        let src = include_str!("../../crates/kernel-image/src/boot/paging_checks_high.rs");
        for needle in [
            "\"mm: tables switched satp={live:#018x}\"",
            "\"mm: user page {TEST_PAGE:#018x} -> {data:#018x}\"",
            "\"mm: refused {FIRMWARE_FRAME:#018x} NotRam\"",
            "\"mm: sstatus SUM clear\"",
        ] {
            assert!(
                src.contains(needle),
                "paging_checks_high.rs lacks `{needle}`"
            );
        }
    }

    /// The two `NotRam` probes are the RISC-V layout's device page and RAM start (xtask-15).
    #[test]
    fn the_riscv64_not_ram_lines_name_addresses_of_layout_rs() {
        let src = include_str!("../../crates/kernel/src/mem/layout.rs");
        let block = src
            .split_once("pub const RISCV64: Layout = Layout {")
            .and_then(|(_, rest)| rest.split_once("};"))
            .map(|(block, _)| block)
            .expect("no `RISCV64` layout in layout.rs");
        for (field, suffix, index) in [("devices: &[0x", "]", 9), ("ram_start: 0x", "", 10)] {
            let hex = block
                .lines()
                .find_map(|l| l.trim().strip_prefix(field))
                .and_then(|r| r.strip_suffix(','))
                .and_then(|r| r.strip_suffix(suffix))
                .expect(field);
            let value = u64::from_str_radix(&hex.replace('_', ""), 16).unwrap();
            assert_eq!(
                RV_PAGING[index],
                format!("mm: refused {value:#018x} NotRam")
            );
        }
    }

    #[test]
    fn aarch64_boots_that_are_not_paging_fail_on_a_table_build_failure() {
        // aarch64 builds its final tables in every scenario, so a failure there must end the
        // wait and fail the run, not wait for the deadline. Mutation: the marker left out of
        // one mode, or the found index not judged.
        assert_a_table_build_failure_fails(
            Arch::Aarch64,
            &[Mode::Normal, Mode::Panic, Mode::Fault, Mode::Entry],
        );
    }

    #[test]
    fn x86_64_non_paging_waits_have_no_table_failure_marker() {
        let arch = Arch::X86_64;
        let facts = arch.run_facts().unwrap();
        for mode in [Mode::Normal, Mode::Panic, Mode::Fault, Mode::Entry] {
            let markers = super::wait_markers(&facts, mode);
            assert!(!markers.contains(&"mm: stopped\n".to_string()), "{arch:?}");
        }
    }

    #[test]
    fn layout_ram_size_equals_the_runners_memory_flag() {
        // `kernel::mem::layout::RAM_SIZE` is what aarch64 maps; it must be what QEMU gives.
        // Mutation: `-m` or `RAM_SIZE` changed alone.
        let src = include_str!("../../crates/kernel/src/mem/layout.rs");
        let hex = src
            .lines()
            .find_map(|l| l.strip_prefix("pub const RAM_SIZE: u64 = 0x"))
            .and_then(|r| r.strip_suffix(';'))
            .expect("no `pub const RAM_SIZE: u64 = 0x..;` in layout.rs");
        let size = u64::from_str_radix(&hex.replace('_', ""), 16).unwrap();
        let flags = crate::qemu::COMMON;
        let at = flags.iter().position(|f| *f == "-m").unwrap();
        assert_eq!(format!("{}M", size >> 20), flags[at + 1]);
        assert!(size.is_multiple_of(1 << 20), "{size:#x}");
    }

    #[test]
    fn the_not_ram_line_names_the_uart_page_of_layout_rs() {
        // Mutation: the verdict's address or `UART_PHYS` changed alone (lesson xtask-15).
        let src = include_str!("../../crates/kernel/src/mem/layout.rs");
        let hex = src
            .lines()
            .find_map(|l| l.strip_prefix("pub const UART_PHYS: u64 = 0x"))
            .and_then(|r| r.strip_suffix(';'))
            .expect("no `pub const UART_PHYS: u64 = 0x..;` in layout.rs");
        let uart = u64::from_str_radix(&hex.replace('_', ""), 16).unwrap();
        let line = format!("mm: refused {uart:#018x} NotRam");
        assert!(A64_PAGING.contains(&line.as_str()), "{line}");
        assert!(
            super::high_half_paging_lines(false)
                .iter()
                .any(|(_, matches)| matches(&line)),
            "{line}"
        );
    }

    #[test]
    fn entry_wait_markers_end_on_stopped_or_a_trap_report() {
        let facts = Arch::Riscv64.run_facts().unwrap();
        assert_eq!(
            super::wait_markers(&facts, Mode::Entry),
            [
                "trap: stopped\n",
                "entry: stopped\n",
                "trap: nested\n",
                "mm: stopped\n"
            ]
        );
    }

    #[test]
    fn the_entry_wait_ends_on_each_of_its_three_lines() {
        for (text, want) in [
            (format!("{ENTRY_OK}after\n"), 1),
            (
                "trap: riscv64 illegal instruction cause=0x2\ntrap: stopped\nafter\n".to_string(),
                0,
            ),
            ("trap: nested\nafter\n".to_string(), 2),
        ] {
            let (found, log) = wait_over(Mode::Entry, &text);
            assert_eq!(found, Some(want), "{text}");
            assert!(!log.contains("after"), "{log}");
        }
    }

    #[test]
    fn entry_lines_are_the_literals_the_kernel_prints() {
        let src = include_str!("../../crates/kernel/src/call.rs");
        for line in ENTRY_OK
            .lines()
            .filter(|l| !l.starts_with("entry: user mode"))
        {
            assert!(
                src.contains(&format!("\"{line}\"")),
                "call.rs lacks `{line}`"
            );
        }
        assert!(src.contains("\"entry: user mode pc={pc:#x} sp={sp:#x}\""));
        assert!(src.contains("\"entry: FAIL {what}\""));
    }

    #[test]
    fn entry_verdict_passes_a_full_log() {
        assert_eq!(entry_verdict(Ok(Some(0)), &entry_log(ENTRY_OK)), Ok(()));
    }

    #[test]
    fn entry_verdict_rejects_each_missing_line() {
        for (what, line) in [
            (
                "user mode",
                "entry: user mode pc=0x0000000080210000 sp=0x0000000080220000\n",
            ),
            ("call", "entry: call 0x7e570001 args ok regs ok pc ok\n"),
            ("verdict", "entry: guest verdict pass\n"),
            ("all passed", "entry: all checks passed\n"),
            ("stopped", "entry: stopped\n"),
        ] {
            let err =
                entry_verdict(Ok(Some(0)), &entry_log(&ENTRY_OK.replace(line, ""))).unwrap_err();
            assert!(err.contains("is missing"), "{what}: {err}");
            let key = if what == "user mode" {
                "entry: user mode pc=0x"
            } else {
                line.trim_end()
            };
            assert!(
                err.contains(&format!("the `{key}` line is missing")),
                "{what}: {err}"
            );
        }
        let log = format!("{BANNER}\n{ENTRY_OK}");
        let err = entry_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("`cap: all checks passed` is missing"), "{err}");
        let log = format!("cap: all checks passed\n{ENTRY_OK}");
        let err = entry_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("banner"), "{err}");
    }

    #[test]
    fn entry_verdict_rejects_lines_out_of_order() {
        let swapped = ENTRY_OK.replace(
            "entry: guest verdict pass\nentry: all checks passed\n",
            "entry: all checks passed\nentry: guest verdict pass\n",
        );
        let err = entry_verdict(Ok(Some(0)), &entry_log(&swapped)).unwrap_err();
        assert!(err.contains("out of order"), "{err}");
        // The user-mode line after the call line.
        let (first, rest) = ENTRY_OK.split_once('\n').unwrap();
        let err = entry_verdict(Ok(Some(0)), &entry_log(&format!("{rest}{first}\n"))).unwrap_err();
        assert!(err.contains("out of order"), "{err}");
    }

    #[test]
    fn entry_verdict_rejects_an_entry_fail_line() {
        // `entry: FAIL` fails the run even when every pass line is there too.
        let log = entry_log(&format!("entry: FAIL guest mask=0x21\n{ENTRY_OK}"));
        let err = entry_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("entry: FAIL guest mask=0x21"), "{err}");
        let named = "entry: FAIL guest mask=0x10000 (bit 16: a register was not zero at entry)";
        let err =
            entry_verdict(Ok(Some(0)), &entry_log(&format!("{named}\n{ENTRY_OK}"))).unwrap_err();
        assert!(err.contains(named), "{err}");
        let log = entry_log("entry: FAIL order\nentry: stopped\n");
        let err = entry_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("entry: FAIL order"), "{err}");
    }

    #[test]
    fn entry_verdict_rejects_a_trap_report_and_a_nested_trap() {
        let report = "trap: riscv64 illegal instruction cause=0x0000000000000002\ntrap: stopped\n";
        let err = entry_verdict(Ok(Some(1)), &entry_log(report)).unwrap_err();
        assert!(err.contains("trap: riscv64 illegal instruction"), "{err}");
        // A report in a log that also reached `entry: stopped` still fails.
        let err =
            entry_verdict(Ok(Some(0)), &entry_log(&format!("{report}{ENTRY_OK}"))).unwrap_err();
        assert!(err.contains("trap: riscv64 illegal instruction"), "{err}");
        let err = entry_verdict(Ok(Some(2)), &entry_log("trap: nested\n")).unwrap_err();
        assert!(err.contains("trap: nested"), "{err}");
        let err = entry_verdict(
            Ok(Some(0)),
            &entry_log(&format!("{ENTRY_OK}trap: nested\n")),
        )
        .unwrap_err();
        assert!(err.contains("trap: nested"), "{err}");
    }

    #[test]
    fn entry_verdict_reports_a_timeout() {
        let err = entry_verdict(Ok(None), &entry_log("")).unwrap_err();
        assert!(err.contains("did not appear"), "{err}");
    }

    // `--entry` on x86_64 (spec 038 section 4.6). The good log is built from the strings of
    // `kernel::call` (the `entry:` lines) and `kernel::trap::report` (the report's format and
    // the `X86Frame` field order); no real log existed when these tests were written.
    const X86_FIELDS: [&str; 23] = [
        "cr2",
        "r15",
        "r14",
        "r13",
        "r12",
        "r11",
        "r10",
        "r9",
        "r8",
        "rdi",
        "rsi",
        "rbp",
        "rbx",
        "rdx",
        "rcx",
        "rax",
        "vector",
        "error_code",
        "rip",
        "cs",
        "rflags",
        "rsp",
        "ss",
    ];
    const X86_ENTRY_HEAD: &str = "entry: user mode pc=0x0000000040100000 sp=0x0000000040105000\n\
        entry: call 0x7e570001 args ok regs ok pc ok\n\
        entry: call 0x7e570003 args ok regs ok pc ok\n\
        entry: guest verdict pass\n\
        entry: user fault next\n";
    const IMAGE_START: &str = "0xffffffff80200000";

    /// `out` (a report's head line) with the register lines, four to a line, and the closing line.
    /// Register `n` holds `n`, except `field`, which holds `value`.
    fn finish_report(
        mut out: String,
        names: &[impl AsRef<str>],
        field: &str,
        value: &str,
    ) -> String {
        use std::fmt::Write as _;
        for (n, name) in names.iter().enumerate() {
            let name = name.as_ref();
            let sep = if n == 0 {
                "  "
            } else if n % 4 == 0 {
                "\n  "
            } else {
                " "
            };
            let held = if name == field {
                value.to_string()
            } else {
                format!("{n:#018x}")
            };
            write!(out, "{sep}{name}={held}").unwrap();
        }
        out.push_str("\ntrap: stopped\n");
        out
    }

    /// The report of a ring-3 load from `addr`, in `kernel::trap::report`'s layout.
    fn x86_report(addr: &str, cs: &str) -> String {
        let out = format!(
            "trap: x86_64 page fault cause=0x000000000000000e pc=0x00000000401000a8 addr={addr}\n"
        );
        finish_report(out, &X86_FIELDS, "cs", cs)
    }

    fn x86_good() -> String {
        format!(
            "{X86_ENTRY_HEAD}{}",
            x86_report(IMAGE_START, "0x0000000000000023")
        )
    }

    fn x86_verdict(found: Result<Option<usize>, String>, entry: &str) -> Result<(), String> {
        let facts = Arch::X86_64.run_facts().unwrap();
        super::entry_fault_verdict(found, &facts, BANNER, &entry_log(entry))
    }

    #[test]
    fn x86_64_entry_wait_ends_on_the_report_the_failure_or_a_nested_trap() {
        let facts = Arch::X86_64.run_facts().unwrap();
        assert_eq!(
            super::wait_markers(&facts, Mode::Entry),
            ["trap: stopped\n", "entry: stopped\n", "trap: nested\n"]
        );
    }

    #[test]
    fn x86_64_entry_wait_ends_on_each_of_its_three_lines() {
        for (text, want) in [
            (format!("{}after\n", x86_good()), 0),
            ("entry: FAIL order\nentry: stopped\nafter\n".to_string(), 1),
            ("trap: nested\nafter\n".to_string(), 2),
        ] {
            let (found, log) = wait_over_on(Arch::X86_64, Mode::Entry, &text);
            assert_eq!(found, Some(want), "{text}");
            assert!(!log.contains("after"), "{log}");
        }
    }

    #[test]
    fn x86_64_entry_report_lines_are_the_kernels() {
        // The check reads `kernel::trap::report`'s own format (xtask-15).
        let src = include_str!("../../crates/kernel/src/trap.rs");
        assert!(src.contains("\"trap: {} {} cause={:#018x} pc={:#018x} addr=\""));
        assert!(src.contains("\"{sep}{name}={value:#018x}\""));
        assert!(src.contains("\"trap: stopped\""));
        assert!(src.contains("rip, cs, rflags, rsp, ss,"));
        let call = include_str!("../../crates/kernel/src/call.rs");
        for line in X86_ENTRY_HEAD
            .lines()
            .filter(|l| !l.starts_with("entry: user mode"))
        {
            assert!(
                call.contains(&format!("\"{line}\"")),
                "call.rs lacks `{line}`"
            );
        }
    }

    #[test]
    fn x86_64_entry_image_start_is_the_load_address() {
        let facts = Arch::X86_64.run_facts().unwrap();
        assert_eq!(format!("{:#018x}", facts.load_address), IMAGE_START);
    }

    #[test]
    fn x86_64_entry_verdict_passes_a_full_log() {
        assert_eq!(x86_verdict(Ok(Some(0)), &x86_good()), Ok(()));
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_missing_second_call_line() {
        let log = x86_good().replace("entry: call 0x7e570003 args ok regs ok pc ok\n", "");
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(
            err.contains("the `entry: call 0x7e570003 args ok regs ok pc ok` line is missing"),
            "{err}"
        );
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_missing_first_call_line() {
        let log = x86_good().replace("entry: call 0x7e570001 args ok regs ok pc ok\n", "");
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("0x7e570001"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_missing_user_fault_next() {
        let log = x86_good().replace("entry: user fault next\n", "");
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("entry: user fault next"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_missing_report() {
        let log = X86_ENTRY_HEAD.to_string();
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("report"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_an_entry_fail_line() {
        let log = format!("entry: FAIL regs rbx\nentry: stopped\n{}", x86_good());
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("entry: FAIL regs rbx"), "{err}");
        let err = x86_verdict(Ok(Some(1)), "entry: FAIL order\nentry: stopped\n").unwrap_err();
        assert!(err.contains("entry: FAIL order"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_stop_before_the_fault_report() {
        // `entry: stopped` without an `entry: FAIL` line: the wait ended on it (marker 1), so the
        // run stopped before the report (spec 038 section 4.6).
        let err = x86_verdict(Ok(Some(1)), "entry: stopped\n").unwrap_err();
        assert!(
            err.contains("stopped before the user-mode fault report"),
            "{err}"
        );
        let err = x86_verdict(Ok(Some(2)), "entry: stopped\n").unwrap_err();
        assert!(
            err.contains("stopped before the user-mode fault report"),
            "{err}"
        );
    }

    #[test]
    fn x86_64_entry_cs_is_the_kernels_user_code_selector() {
        // The expected `cs` is `kernel::trap::SEL_USER_CODE` formatted as the report does
        // (`{:#018x}`); read from the source that defines it (xtask-15).
        let src = include_str!("../../crates/kernel/src/trap.rs");
        let hex = src
            .lines()
            .find_map(|l| {
                l.trim()
                    .strip_prefix("pub const SEL_USER_CODE: u16 = 0x")?
                    .strip_suffix(';')
            })
            .expect("trap.rs defines SEL_USER_CODE as a hex literal");
        let selector = u64::from_str_radix(hex, 16).unwrap();
        let facts = Arch::X86_64.run_facts().unwrap();
        let (field, value) = facts.entry_ends_in_fault.unwrap().user_field;
        let selector = format!("{selector:#018x}");
        assert_eq!(field, "cs");
        assert_eq!(value, super::UserEvidence::Equals(selector.leak()));
    }

    #[test]
    fn x86_64_entry_verdict_rejects_cs_zero() {
        let log = format!("{X86_ENTRY_HEAD}{}", x86_report(IMAGE_START, "0x0"));
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("cs"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_kernel_cs() {
        let log = format!(
            "{X86_ENTRY_HEAD}{}",
            x86_report(IMAGE_START, "0x0000000000000008")
        );
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("cs"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_report_without_cs() {
        let log = x86_good().replace(" cs=0x0000000000000023", "");
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("cs"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_wrong_addr() {
        let log = format!(
            "{X86_ENTRY_HEAD}{}",
            x86_report("0x0000000010000000", "0x0000000000000023")
        );
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("addr"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_addr_none() {
        let log = format!(
            "{X86_ENTRY_HEAD}{}",
            x86_report("none", "0x0000000000000023")
        );
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("addr"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_another_cause() {
        let log = x86_good().replace("page fault", "general protection");
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("page fault"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_nested_trap() {
        let err = x86_verdict(Ok(Some(2)), &format!("{X86_ENTRY_HEAD}trap: nested\n")).unwrap_err();
        assert!(err.contains("trap: nested"), "{err}");
        // Even if the wait ended on the report's last line.
        let log = format!("{}trap: nested\n", x86_good());
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("trap: nested"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_lines_out_of_order() {
        let log = x86_good().replace(
            "entry: guest verdict pass\nentry: user fault next\n",
            "entry: user fault next\nentry: guest verdict pass\n",
        );
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("out of order"), "{err}");
        let log = x86_good().replace(
            "entry: call 0x7e570001 args ok regs ok pc ok\nentry: call 0x7e570003 args ok regs ok pc ok\n",
            "entry: call 0x7e570003 args ok regs ok pc ok\nentry: call 0x7e570001 args ok regs ok pc ok\n",
        );
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("out of order"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_the_report_before_the_calls() {
        let log = format!(
            "{}{X86_ENTRY_HEAD}",
            x86_report(IMAGE_START, "0x0000000000000023")
        );
        let err = x86_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.contains("out of order"), "{err}");
    }

    #[test]
    fn x86_64_entry_verdict_rejects_a_missing_banner_cap_line_and_timeout() {
        let facts = Arch::X86_64.run_facts().unwrap();
        let v = |log: &str| super::entry_fault_verdict(Ok(Some(0)), &facts, BANNER, log);
        let err = v(&format!("cap: all checks passed\n{}", x86_good())).unwrap_err();
        assert!(err.contains("banner"), "{err}");
        let err = v(&format!("{BANNER}\n{}", x86_good())).unwrap_err();
        assert!(err.contains("`cap: all checks passed` is missing"), "{err}");
        let err = x86_verdict(Ok(None), "").unwrap_err();
        assert!(err.contains("did not appear"), "{err}");
    }

    // `--entry` on aarch64 (spec 049 section 4.6): the report is a data abort from EL0.
    const A64_ENTRY_HEAD: &str = "entry: user mode pc=0x0000000040100000 sp=0x0000000040105000\n\
        entry: call 0x7e570001 args ok regs ok pc ok\n\
        entry: guest verdict pass\n\
        entry: user fault next\n";
    const A64_IMAGE_START: &str = "0xffff000040200000";
    const A64_LOWER: &str = "0x0000000000000008";

    /// The report of an EL0 load from `addr`, in `kernel::trap::report`'s layout.
    fn a64_report(cause: &str, addr: &str, source: &str) -> String {
        let out = format!(
            "trap: aarch64 {cause} cause=0x000000009200000f pc=0x0000000040100200 addr={addr}\n"
        );
        let names: Vec<String> = (0..31)
            .map(|n| format!("x{n}"))
            .chain(["sp", "elr", "spsr", "esr", "far", "source"].map(String::from))
            .collect();
        finish_report(out, &names, "source", source)
    }

    fn a64_good() -> String {
        format!(
            "{A64_ENTRY_HEAD}{}",
            a64_report("data abort lower", A64_IMAGE_START, A64_LOWER)
        )
    }

    fn a64_verdict(found: Result<Option<usize>, String>, entry: &str) -> Result<(), String> {
        let facts = Arch::Aarch64.run_facts().unwrap();
        super::entry_fault_verdict(found, &facts, BANNER, &entry_log(entry))
    }

    #[test]
    fn aarch64_entry_wait_ends_on_the_report_the_failure_or_a_nested_trap() {
        let facts = Arch::Aarch64.run_facts().unwrap();
        assert_eq!(
            super::wait_markers(&facts, Mode::Entry),
            [
                "trap: stopped\n",
                "entry: stopped\n",
                "trap: nested\n",
                "mm: stopped\n"
            ]
        );
    }

    #[test]
    fn aarch64_entry_verdict_passes_a_full_log() {
        assert_eq!(a64_verdict(Ok(Some(0)), &a64_good()), Ok(()));
    }

    #[test]
    fn aarch64_entry_verdict_rejects_a_missing_report() {
        let err = a64_verdict(Ok(Some(0)), A64_ENTRY_HEAD).unwrap_err();
        assert!(
            err.starts_with("the fault report (`trap: aarch64 data abort lower"),
            "{err}"
        );
    }

    #[test]
    fn aarch64_entry_verdict_rejects_each_missing_line() {
        for line in A64_ENTRY_HEAD
            .lines()
            .filter(|l| !l.starts_with("entry: user mode"))
        {
            let log = a64_good().replace(&format!("{line}\n"), "");
            let err = a64_verdict(Ok(Some(0)), &log).unwrap_err();
            assert!(
                err.starts_with(&format!("the `{line}` line is missing")),
                "{err}"
            );
        }
    }

    #[test]
    fn aarch64_entry_verdict_rejects_entry_stopped() {
        let log = format!("{}entry: stopped\n", a64_good());
        let err = a64_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.starts_with("the run printed `entry: stopped`"), "{err}");
        let err = a64_verdict(Ok(Some(1)), "entry: stopped\n").unwrap_err();
        assert!(err.starts_with("the run stopped before"), "{err}");
    }

    #[test]
    fn aarch64_entry_verdict_rejects_a_wrong_addr() {
        let log = format!(
            "{A64_ENTRY_HEAD}{}",
            a64_report("data abort lower", "0x0000000010000000", A64_LOWER)
        );
        let err = a64_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.starts_with("the report's addr is"), "{err}");
    }

    #[test]
    fn aarch64_entry_verdict_rejects_a_fault_from_the_kernel() {
        let log = format!(
            "{A64_ENTRY_HEAD}{}",
            a64_report("data abort current", A64_IMAGE_START, A64_LOWER)
        );
        let err = a64_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.starts_with("the fault report"), "{err}");
    }

    #[test]
    fn aarch64_entry_verdict_rejects_a_vector_entry_that_is_not_lower_el() {
        let log = format!(
            "{A64_ENTRY_HEAD}{}",
            a64_report("data abort lower", A64_IMAGE_START, "0x0000000000000004")
        );
        let err = a64_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.starts_with("the report's source is"), "{err}");
    }

    #[test]
    fn aarch64_entry_report_lines_are_the_kernels() {
        let src = include_str!("../../crates/kernel/src/trap.rs");
        assert!(src.contains("0x24 => \"data abort lower\""));
        assert!(src.contains("x19, x20, x21, x22, x23, x24, x25, x26, x27, x28, x29, x30,"));
        assert!(src.contains("sp, elr, spsr, esr, far, source,"));
        let call = include_str!("../../crates/kernel/src/call.rs");
        for line in A64_ENTRY_HEAD
            .lines()
            .filter(|l| !l.starts_with("entry: user mode"))
        {
            assert!(
                call.contains(&format!("\"{line}\"")),
                "call.rs lacks `{line}`"
            );
        }
    }

    // `--entry` on riscv64 (spec 050 section 4.6): the report is a load page fault with
    // `sstatus.SPP` clear, so it was taken from U-mode.
    const RV_ENTRY_HEAD: &str = "entry: user mode pc=0x40100000 sp=0x40105000\n\
        entry: call 0x7e570001 args ok regs ok pc ok\n\
        entry: guest verdict pass\n\
        entry: user fault next\n";
    const RV_IMAGE_START: &str = "0xffffffc080200000";
    /// `sstatus` with `SPP` (bit 8) clear, other bits set.
    const RV_SSTATUS_USER: &str = "0x0000000200000020";
    const RV_LOAD_FAULT: &str = "load page fault cause=0x000000000000000d";

    /// The report of a load from `addr`, in `kernel::trap::report`'s layout.
    fn rv_report(cause: &str, addr: &str, sstatus: &str) -> String {
        let out = format!("trap: riscv64 {cause} pc=0x0000000040100200 addr={addr}\n");
        let names = [
            "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3", "a4",
            "a5", "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "t3",
            "t4", "t5", "t6", "sepc", "sstatus", "scause", "stval",
        ];
        finish_report(out, &names, "sstatus", sstatus)
    }

    fn rv_entry_with(cause: &str, addr: &str, sstatus: &str) -> String {
        format!("{RV_ENTRY_HEAD}{}", rv_report(cause, addr, sstatus))
    }

    fn rv_good() -> String {
        rv_entry_with(RV_LOAD_FAULT, RV_IMAGE_START, RV_SSTATUS_USER)
    }

    fn rv_entry_verdict(found: Result<Option<usize>, String>, entry: &str) -> Result<(), String> {
        let facts = Arch::Riscv64.run_facts().unwrap();
        super::entry_fault_verdict(found, &facts, BANNER, &entry_log(entry))
    }

    #[test]
    fn riscv64_entry_verdict_passes_a_full_log() {
        assert_eq!(rv_entry_verdict(Ok(Some(0)), &rv_good()), Ok(()));
    }

    #[test]
    fn riscv64_entry_verdict_rejects_a_missing_report() {
        let err = rv_entry_verdict(Ok(Some(0)), RV_ENTRY_HEAD).unwrap_err();
        assert!(
            err.starts_with("the fault report (`trap: riscv64 load page fault"),
            "{err}"
        );
    }

    #[test]
    fn riscv64_entry_verdict_rejects_each_missing_line() {
        for line in RV_ENTRY_HEAD
            .lines()
            .filter(|l| !l.starts_with("entry: user mode"))
        {
            let log = rv_good().replace(&format!("{line}\n"), "");
            let err = rv_entry_verdict(Ok(Some(0)), &log).unwrap_err();
            assert!(
                err.starts_with(&format!("the `{line}` line is missing")),
                "{err}"
            );
        }
    }

    #[test]
    fn riscv64_entry_verdict_rejects_entry_stopped() {
        let log = format!("{}entry: stopped\n", rv_good());
        let err = rv_entry_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.starts_with("the run printed `entry: stopped`"), "{err}");
    }

    #[test]
    fn riscv64_entry_verdict_rejects_a_wrong_addr() {
        let log = rv_entry_with(RV_LOAD_FAULT, "0x0000000008000000", RV_SSTATUS_USER);
        let err = rv_entry_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.starts_with("the report's addr is"), "{err}");
    }

    #[test]
    fn riscv64_entry_verdict_rejects_another_cause() {
        let log = rv_entry_with(
            "instruction page fault cause=0x000000000000000c",
            RV_IMAGE_START,
            RV_SSTATUS_USER,
        );
        let err = rv_entry_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.starts_with("the fault report"), "{err}");
    }

    #[test]
    fn riscv64_entry_verdict_rejects_a_report_from_s_mode() {
        let log = rv_entry_with(RV_LOAD_FAULT, RV_IMAGE_START, "0x0000000200000120");
        let err = rv_entry_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.starts_with("the report's sstatus is"), "{err}");
    }

    #[test]
    fn riscv64_entry_verdict_rejects_a_report_without_sstatus() {
        let log = rv_good().replace("sstatus=", "status=");
        let err = rv_entry_verdict(Ok(Some(0)), &log).unwrap_err();
        assert!(err.starts_with("the report's sstatus is None"), "{err}");
    }

    #[test]
    fn riscv64_entry_report_lines_are_the_kernels() {
        let src = include_str!("../../crates/kernel/src/trap.rs");
        assert!(src.contains("13 => \"load page fault\""));
        assert!(src.contains("sepc, sstatus, scause, stval,"));
        let call = include_str!("../../crates/kernel/src/call.rs");
        for line in RV_ENTRY_HEAD
            .lines()
            .filter(|l| !l.starts_with("entry: user mode"))
        {
            assert!(
                call.contains(&format!("\"{line}\"")),
                "call.rs lacks `{line}`"
            );
        }
    }

    fn repeat_of(args: &[&str]) -> Result<Option<u32>, String> {
        let mut all = vec!["run", "--arch", "riscv64"];
        all.extend_from_slice(args);
        match parse(&all) {
            Ok(Command::Run { repeat, .. }) => Ok(repeat),
            Ok(other) => panic!("{other:?}"),
            Err(e) => Err(e),
        }
    }

    #[test]
    fn repeat_accepts_one_to_one_hundred() {
        // Mutation: the range off by one at either end, or the count dropped.
        assert_eq!(repeat_of(&["--repeat", "20"]), Ok(Some(20)));
        assert_eq!(repeat_of(&["--repeat", "1"]), Ok(Some(1)));
        assert_eq!(repeat_of(&["--repeat", "100"]), Ok(Some(100)));
        assert_eq!(repeat_of(&[]), Ok(None));
    }

    #[test]
    fn repeat_rejects_bad_counts_and_repeats() {
        for bad in ["0", "101", "x", "-1", "", "2.5"] {
            let err = repeat_of(&["--repeat", bad]).unwrap_err();
            assert!(err.contains("--repeat"), "{bad}: {err}");
        }
        let err = repeat_of(&["--repeat"]).unwrap_err();
        assert!(err.contains("needs a count"), "{err}");
        let err = repeat_of(&["--repeat", "2", "--repeat", "3"]).unwrap_err();
        assert!(err.contains("twice"), "{err}");
        let err = parse(&["build", "--arch", "riscv64", "--repeat", "2"]).unwrap_err();
        assert!(err.contains("unknown flag"), "{err}");
    }

    #[test]
    fn repeat_cannot_be_combined_with_a_mode() {
        for mode in ["--panic", "--fault", "--paging", "--entry"] {
            for args in [["--repeat", "2", mode], [mode, "--repeat", "2"]] {
                let mut all = vec!["run", "--arch", "x86_64"];
                all.extend_from_slice(&args);
                let err = parse(&all).unwrap_err();
                assert!(err.contains("--repeat"), "{mode}: {err}");
            }
        }
    }

    #[test]
    fn repeat_boots_runs_every_boot_and_keeps_the_failed_logs() {
        let dir = crate::qemu::tests::temp("repeat");
        let log = dir.join("riscv64.log");
        // Stale failure logs go; other files stay.
        std::fs::write(dir.join("riscv64-fail-9.log"), "stale").unwrap();
        std::fs::write(dir.join("aarch64-fail-1.log"), "other arch").unwrap();
        let mut seen = Vec::new();
        let result = super::repeat_boots("riscv64", 6, &log, |i| {
            seen.push(i);
            std::fs::write(&log, format!("boot {i}")).unwrap();
            if i == 2 || i == 5 {
                Err(format!("boot {i} failed"))
            } else {
                Ok(())
            }
        });
        assert_eq!(seen, [1, 2, 3, 4, 5, 6]);
        assert_eq!(result, Err("repeat riscv64: 4/6 boots passed".to_string()));
        let read = |n: &str| std::fs::read_to_string(dir.join(n));
        assert_eq!(read("riscv64-fail-2.log").unwrap(), "boot 2");
        assert_eq!(read("riscv64-fail-5.log").unwrap(), "boot 5");
        assert!(read("riscv64-fail-9.log").is_err());
        assert!(read("riscv64-fail-1.log").is_err());
        assert_eq!(read("aarch64-fail-1.log").unwrap(), "other arch");
    }

    #[test]
    fn repeat_boots_all_passing_is_ok() {
        let dir = crate::qemu::tests::temp("repeat-ok");
        let log = dir.join("riscv64.log");
        assert_eq!(super::repeat_boots("riscv64", 3, &log, |_| Ok(())), Ok(()));
    }

    #[test]
    fn hext_flags_parse_in_either_order_and_only_for_run() {
        let hext = |no_h| {
            Ok(Command::Run {
                arch: Arch::Riscv64,
                mode: Mode::Hext { no_h },
                repeat: None,
                release: false,
            })
        };
        assert_eq!(parse(&["run", "--arch", "riscv64", "--hext"]), hext(false));
        assert_eq!(parse(&["run", "--hext", "--arch", "riscv64"]), hext(false));
        assert_eq!(
            parse(&["run", "--arch", "riscv64", "--hext", "--no-h"]),
            hext(true)
        );
        assert_eq!(
            parse(&["run", "--no-h", "--hext", "--arch", "riscv64"]),
            hext(true)
        );
        for args in [
            &["build", "--arch", "riscv64", "--hext"][..],
            &["run", "--arch", "riscv64", "--no-h"],
            &["run", "--arch", "riscv64", "--hext", "--hext"],
            &["run", "--arch", "riscv64", "--hext", "--no-h", "--no-h"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
        let err = parse(&["run", "--arch", "riscv64", "--no-h"]).unwrap_err();
        assert!(err.contains("--no-h") && err.contains("--hext"), "{err}");
    }

    #[test]
    fn hext_is_refused_where_the_table_has_no_cause() {
        for (arch, name) in [(Arch::Aarch64, "aarch64"), (Arch::X86_64, "x86_64")] {
            assert_eq!(arch.run_facts().unwrap().hext_cause, None);
            let err = parse(&["run", "--arch", name, "--hext"]).unwrap_err();
            assert!(err.contains("`--hext` is not available on"), "{err}");
        }
        assert_eq!(
            Arch::Riscv64.run_facts().unwrap().hext_cause,
            Some("illegal instruction")
        );
    }

    #[test]
    fn hext_cannot_be_combined_with_another_mode_or_repeat() {
        for other in ["--panic", "--fault", "--paging", "--entry"] {
            for args in [["--hext", other], [other, "--hext"]] {
                let mut all = vec!["run", "--arch", "riscv64"];
                all.extend_from_slice(&args);
                assert!(parse(&all).is_err(), "{args:?}");
            }
        }
        let err = parse(&["run", "--arch", "riscv64", "--hext", "--repeat", "2"]).unwrap_err();
        assert!(err.contains("--repeat"), "{err}");
    }

    #[test]
    fn only_the_no_h_run_gets_a_cpu_argument() {
        assert_eq!(
            super::mode_args(Mode::Hext { no_h: true }),
            ["-cpu", "rv64,h=off"]
        );
        for mode in [
            Mode::Hext { no_h: false },
            Mode::Normal,
            Mode::Panic,
            Mode::Fault,
            Mode::Paging,
            Mode::Entry,
        ] {
            assert!(super::mode_args(mode).is_empty(), "{mode:?}");
        }
    }

    #[test]
    fn hext_wait_markers_end_on_present_or_stopped_and_only_they_name_hext() {
        let facts = Arch::Riscv64.run_facts().unwrap();
        let pos = super::wait_markers(&facts, Mode::Hext { no_h: false });
        assert_eq!(pos[0], "hext: present\n");
        assert!(pos.contains(&"cap: FAIL".to_string()));
        assert!(pos.contains(&"trap: nested\n".to_string()));
        assert!(pos.contains(&"trap: stopped\n".to_string()));
        let neg = super::wait_markers(&facts, Mode::Hext { no_h: true });
        assert_eq!(neg[0], "trap: stopped\n");
        assert!(neg.contains(&"cap: FAIL".to_string()));
        assert!(neg.contains(&"trap: nested\n".to_string()));
        for mode in [
            Mode::Normal,
            Mode::Panic,
            Mode::Fault,
            Mode::Paging,
            Mode::Entry,
        ] {
            for arch in [Arch::Riscv64, Arch::Aarch64, Arch::X86_64] {
                let m = super::wait_markers(&arch.run_facts().unwrap(), mode);
                assert!(m.iter().all(|l| !l.contains("hext:")), "{mode:?}: {m:?}");
            }
        }
    }

    const HEXT_PROBE: &str = "hext: probe at 0x80201824";
    const HEXT_HSTATUS: &str = "hext: hstatus=0x200000000";
    const HEXT_HGATP: &str = "hext: hgatp sv39x4=yes sv48x4=yes sv57x4=yes bare=yes";
    // The tail of a real run (`cargo xtask run --arch riscv64 --hext`, step 3's capture).
    const HEXT_POSITIVE_TAIL: &str = "cap: inspect root -> carved 0
cap: all checks passed
hext: probe at 0x80201824
hext: hstatus=0x200000000
hext: hgatp sv39x4=yes sv48x4=yes sv57x4=yes bare=yes
hext: present
";
    // The tail of a real run with `--no-h`: the trap report and its register dump.
    const HEXT_NEGATIVE_TAIL: &str = "cap: inspect root -> carved 0
cap: all checks passed
hext: probe at 0x80201824
trap: riscv64 illegal instruction cause=0x0000000000000002 pc=0x0000000080201824 addr=none
  ra=0x0000000080201904 sp=0x000000008020c0b0 gp=0x0000000000000000 tp=0x0000000080046000
  sepc=0x0000000080201824
  sstatus=0x8000000200006100 scause=0x0000000000000002 stval=0x00000000600022f3
trap: stopped
";

    fn hext_log(tail: &str) -> String {
        format!("{BANNER}\n{tail}")
    }

    fn hext_verdict(found: Option<usize>, no_h: bool, log: &str) -> Result<(), String> {
        let facts = Arch::Riscv64.run_facts().unwrap();
        super::hext_verdict(Ok(found), &facts, "riscv64", BANNER, no_h, log)
    }

    /// The marker was seen (a naive check passes), yet the verdict fails naming `what`.
    fn hext_fails(no_h: bool, log: &str, what: &str) {
        let err = hext_verdict(Some(0), no_h, log).unwrap_err();
        assert_names(&err, what);
    }

    /// `what` is in the verdict's own wording, the part before the log tail (which holds the log's
    /// own lines and so would satisfy a loose `what`).
    fn assert_names(err: &str, what: &str) {
        let (head, _) = err
            .split_once("; last lines of the log")
            .unwrap_or_else(|| panic!("no log tail: {err}"));
        assert!(head.contains(what), "{err}");
    }

    #[test]
    fn hext_positive_passes_the_real_log() {
        assert_eq!(
            hext_verdict(Some(0), false, &hext_log(HEXT_POSITIVE_TAIL)),
            Ok(())
        );
    }

    #[test]
    fn hext_negative_passes_the_real_log() {
        assert_eq!(
            hext_verdict(Some(0), true, &hext_log(HEXT_NEGATIVE_TAIL)),
            Ok(())
        );
    }

    #[test]
    fn hext_positive_needs_the_banner() {
        hext_fails(false, HEXT_POSITIVE_TAIL, "banner");
    }

    #[test]
    fn hext_negative_needs_the_banner() {
        hext_fails(true, HEXT_NEGATIVE_TAIL, "banner");
    }

    #[test]
    fn hext_positive_needs_the_cap_line() {
        let log = hext_log(&HEXT_POSITIVE_TAIL.replace("cap: all checks passed\n", ""));
        hext_fails(false, &log, "cap: all checks passed");
    }

    #[test]
    fn hext_negative_needs_the_cap_line() {
        let log = hext_log(&HEXT_NEGATIVE_TAIL.replace("cap: all checks passed\n", ""));
        hext_fails(true, &log, "cap: all checks passed");
    }

    #[test]
    fn hext_positive_needs_the_probe_line() {
        let log = hext_log(&HEXT_POSITIVE_TAIL.replace(&format!("{HEXT_PROBE}\n"), ""));
        hext_fails(false, &log, "hext: probe at");
    }

    #[test]
    fn hext_negative_needs_the_probe_line() {
        let log = hext_log(&HEXT_NEGATIVE_TAIL.replace(&format!("{HEXT_PROBE}\n"), ""));
        hext_fails(true, &log, "hext: probe at");
    }

    #[test]
    fn hext_positive_needs_the_hstatus_line() {
        let log = hext_log(&HEXT_POSITIVE_TAIL.replace(&format!("{HEXT_HSTATUS}\n"), ""));
        hext_fails(false, &log, "hext: hstatus");
    }

    #[test]
    fn hext_positive_needs_the_hgatp_line() {
        let log = hext_log(&HEXT_POSITIVE_TAIL.replace(&format!("{HEXT_HGATP}\n"), ""));
        hext_fails(false, &log, "hext: hgatp");
    }

    #[test]
    fn hext_positive_rejects_present_before_the_others() {
        // Every line is there, and `present` ends the log's marker search, but it is not last.
        let log = hext_log(&format!(
            "cap: all checks passed\n{HEXT_PROBE}\nhext: present\n{HEXT_HSTATUS}\n{HEXT_HGATP}\n"
        ));
        hext_fails(false, &log, "hext: present");
    }

    #[test]
    fn hext_positive_rejects_hgatp_before_hstatus() {
        let log = hext_log(&format!(
            "cap: all checks passed\n{HEXT_PROBE}\n{HEXT_HGATP}\n{HEXT_HSTATUS}\nhext: present\n"
        ));
        hext_fails(false, &log, "hext: hgatp");
    }

    #[test]
    fn hext_positive_rejects_the_probe_before_the_cap_line() {
        let log = hext_log(&format!(
            "{HEXT_PROBE}\ncap: all checks passed\n{HEXT_HSTATUS}\n{HEXT_HGATP}\nhext: present\n"
        ));
        hext_fails(false, &log, "hext: probe at");
    }

    #[test]
    fn hext_positive_rejects_bare_no() {
        let log = hext_log(&HEXT_POSITIVE_TAIL.replace("bare=yes", "bare=no"));
        hext_fails(false, &log, "bare=yes");
    }

    #[test]
    fn hext_positive_rejects_sv39x4_no() {
        let log = hext_log(&HEXT_POSITIVE_TAIL.replace("sv39x4=yes", "sv39x4=no"));
        hext_fails(false, &log, "sv39x4=yes");
    }

    #[test]
    fn hext_positive_accepts_sv48x4_and_sv57x4_no() {
        let log = hext_log(
            &HEXT_POSITIVE_TAIL
                .replace("sv48x4=yes", "sv48x4=no")
                .replace("sv57x4=yes", "sv57x4=no"),
        );
        assert_eq!(hext_verdict(Some(0), false, &log), Ok(()));
    }

    #[test]
    fn hext_positive_rejects_a_trap_line() {
        // The marker was seen and every line is in order; a trap line sits between them.
        let log = hext_log(&HEXT_POSITIVE_TAIL.replace(
            &format!("{HEXT_HSTATUS}\n"),
            &format!("{HEXT_HSTATUS}\ntrap: riscv64 illegal instruction cause=0x2\n"),
        ));
        hext_fails(false, &log, "a trap in the positive run");
    }

    fn hext_marker_err(found: usize, no_h: bool, tail: &str) -> String {
        hext_verdict(Some(found), no_h, &hext_log(tail)).unwrap_err()
    }

    #[test]
    fn hext_positive_reports_trap_stopped() {
        assert_names(
            &hext_marker_err(3, false, HEXT_NEGATIVE_TAIL),
            "a trap in the positive run (`trap: stopped`)",
        );
    }

    #[test]
    fn hext_reports_cap_fail() {
        assert_names(
            &hext_marker_err(1, false, HEXT_NEGATIVE_TAIL),
            "the kernel reported `cap: FAIL`",
        );
        assert_names(
            &hext_marker_err(1, true, HEXT_NEGATIVE_TAIL),
            "the kernel reported `cap: FAIL`",
        );
    }

    #[test]
    fn hext_reports_trap_nested() {
        assert_names(
            &hext_marker_err(2, true, HEXT_NEGATIVE_TAIL),
            "a trap while reporting a trap (`trap: nested`)",
        );
        assert_names(
            &hext_marker_err(2, false, HEXT_POSITIVE_TAIL),
            "a trap while reporting a trap (`trap: nested`)",
        );
    }

    #[test]
    fn hext_negative_reports_present() {
        assert_names(
            &hext_marker_err(3, true, HEXT_POSITIVE_TAIL),
            "`hext: present` appeared although the H extension was turned off",
        );
    }

    #[test]
    fn hext_positive_rejects_hstatus_found_only_before_the_probe() {
        // Order cap, hstatus, probe, hgatp, present: the hstatus line precedes the probe.
        let log = hext_log(&format!(
            "cap: all checks passed\n{HEXT_HSTATUS}\n{HEXT_PROBE}\n{HEXT_HGATP}\nhext: present\n"
        ));
        hext_fails(
            false,
            &log,
            "`hext: hstatus=0x<h>` line is missing after the probe",
        );
    }

    #[test]
    fn the_hext_markers_are_literals_in_the_kernel_report() {
        // Copies of what `crates/kernel/src/hext.rs` prints (lesson xtask-15); the report formats
        // its numbers, so the source holds `{:#x}` where the log holds `0x<hex>`.
        let src = include_str!("../../crates/kernel/src/hext.rs");
        let hstatus = super::HEXT_HSTATUS_HEAD.strip_suffix("0x").unwrap();
        // The three heads start a line that goes on, so only the opening quote is checked.
        for literal in [super::HEXT_PROBE_HEAD, hstatus, super::HEXT_HGATP_HEAD] {
            assert!(src.contains(&format!("\"{literal}")), "{literal:?}");
        }
        // `hext: present` is a whole line (the wait marker and the verdict compare it whole), so
        // the closing quote is checked too.
        let present = super::HEXT_PRESENT.trim_end();
        assert!(src.contains(&format!("\"{present}\"")), "{present:?}");
        assert!(src.contains(&format!("{hstatus}{{:#x}}")));
        // The verdict reads `sv39x4=yes` and `bare=yes`: the words and the `yes` come from here.
        assert!(src.contains("sv39x4={}") && src.contains("bare={}") && src.contains("\"yes\""));
    }

    #[test]
    fn hext_negative_needs_a_trap() {
        let log = hext_log(&format!(
            "cap: all checks passed\n{HEXT_PROBE}\nsomething else\n"
        ));
        hext_fails(true, &log, "trap: riscv64");
    }

    #[test]
    fn hext_negative_rejects_another_cause_name() {
        let log = hext_log(&HEXT_NEGATIVE_TAIL.replace("illegal instruction", "load access fault"));
        hext_fails(true, &log, "load access fault");
    }

    #[test]
    fn hext_negative_rejects_another_cause_code() {
        let log = hext_log(
            &HEXT_NEGATIVE_TAIL
                .replace("cause=0x0000000000000002 pc", "cause=0x0000000000000005 pc"),
        );
        hext_fails(true, &log, "cause code");
    }

    #[test]
    fn hext_negative_rejects_another_pc() {
        let log =
            hext_log(&HEXT_NEGATIVE_TAIL.replace("pc=0x0000000080201824", "pc=0x0000000080201828"));
        hext_fails(true, &log, "report's pc is");
    }

    #[test]
    fn hext_negative_rejects_an_address() {
        let log = hext_log(&HEXT_NEGATIVE_TAIL.replace("addr=none", "addr=0x0000000000000000"));
        hext_fails(true, &log, "report's addr is");
    }

    #[test]
    fn hext_negative_rejects_an_hstatus_line() {
        let log = hext_log(
            &HEXT_NEGATIVE_TAIL.replace("trap: riscv64", &format!("{HEXT_HSTATUS}\ntrap: riscv64")),
        );
        hext_fails(true, &log, "hext: hstatus");
    }

    #[test]
    fn hext_negative_rejects_an_hext_line_after_the_report() {
        let log = hext_log(&HEXT_NEGATIVE_TAIL.replace(
            "trap: stopped\n",
            "hext: hgatp sv39x4=yes sv48x4=yes sv57x4=yes bare=yes\ntrap: stopped\n",
        ));
        hext_fails(true, &log, "appeared after the trap report");
    }

    #[test]
    fn manifest_sets_overflow_checks_in_release_only() {
        // Mutation: the release key dropped or false, or `overflow-checks` set under dev.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Cargo.toml");
        let manifest: toml::Table = std::fs::read_to_string(path).unwrap().parse().unwrap();
        let key = |profile: &str| {
            manifest
                .get("profile")?
                .get(profile)?
                .get("overflow-checks")
        };
        assert_eq!(key("release").and_then(toml::Value::as_bool), Some(true));
        assert_eq!(key("dev"), None);
    }
}
