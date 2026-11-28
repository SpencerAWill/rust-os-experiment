//! Check 6 of `doctor`: smoke-boot each architecture's firmware under QEMU (spec section 4.3).

use super::{Line, Runner, State, Status};
use crate::qemu::{COMMON, run_one, sweep};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const C: &str = "smoke-boot";

/// One smoke boot: a QEMU command, the serial marker to wait for, and the deadline.
pub(super) struct Boot {
    pub name: &'static str,
    pub program: &'static str,
    /// Arguments beyond the common flags; `{fw}` is replaced by the firmware path and `{accel}` by
    /// `-cpu host -accel hvf` (macOS arm64) or `-cpu max -accel tcg`.
    pub args: &'static [&'static str],
    /// The firmware files (from check 4) this boot needs; the first is the one `{fw}` becomes.
    pub firmware: &'static [&'static str],
    pub marker: &'static str,
    pub deadline_secs: u64,
}

pub(super) const BOOTS: [Boot; 5] = [
    Boot {
        name: "x86_64-bios",
        program: "qemu-system-x86_64",
        args: &[],
        firmware: &[],
        marker: "SeaBIOS",
        deadline_secs: 20,
    },
    Boot {
        name: "x86_64-uefi",
        program: "qemu-system-x86_64",
        args: &[
            "-M",
            "q35",
            "-drive",
            "if=pflash,format=raw,readonly=on,file={fw}",
        ],
        firmware: &["edk2-x86_64-code.fd"],
        marker: "UEFI Interactive Shell",
        deadline_secs: 60,
    },
    Boot {
        name: "aarch64-uefi",
        program: "qemu-system-aarch64",
        args: &["-M", "virt", "{accel}", "-bios", "{fw}"],
        firmware: &["edk2-aarch64-code.fd"],
        marker: "UEFI firmware",
        deadline_secs: 30,
    },
    Boot {
        name: "riscv64-opensbi",
        program: "qemu-system-riscv64",
        args: &["-M", "virt", "-bios", "default"],
        firmware: &["opensbi-riscv64-generic-fw_dynamic.bin"],
        marker: "OpenSBI v",
        deadline_secs: 20,
    },
    Boot {
        name: "riscv64-uefi",
        program: "qemu-system-riscv64",
        args: &[
            "-M",
            "virt",
            "-drive",
            "if=pflash,unit=0,format=raw,readonly=on,file={fw}",
        ],
        firmware: &[
            "edk2-riscv-code.fd",
            "opensbi-riscv64-generic-fw_dynamic.bin",
        ],
        marker: "UEFI v",
        deadline_secs: 60,
    },
];

/// The arguments of `boot` (after the program), with the firmware path filled in.
pub(super) fn command(boot: &Boot, firmware: Option<&Path>, mac_arm64: bool) -> Vec<String> {
    let mut out: Vec<String> = COMMON.iter().map(|a| (*a).to_string()).collect();
    out.extend(["-name".to_string(), format!("xtask-doctor-{}", boot.name)]);
    for arg in boot.args {
        if *arg == "{accel}" {
            let accel = if mac_arm64 {
                "-cpu host -accel hvf"
            } else {
                "-cpu max -accel tcg"
            };
            out.extend(accel.split(' ').map(str::to_string));
        } else {
            let fw = firmware.map_or_else(String::new, |p| p.display().to_string());
            out.push(arg.replace("{fw}", &fw));
        }
    }
    out
}

/// Check 6: every boot of [`BOOTS`], one after another. A boot whose prerequisite an earlier
/// check found missing is `FAIL` without running anything.
pub(super) fn check(
    state: &State,
    root: &Result<PathBuf, String>,
    mac_arm64: bool,
    runner: &dyn Runner,
) -> Vec<Line> {
    let mut lines = sweep(runner, C);
    lines.extend(BOOTS.iter().map(|boot| {
        let fail = |detail: String| Line::new(Status::Fail, C, boot.name, detail);
        if !state.qemu_usable(boot.program) {
            return fail(format!("{} not usable, see check host-tools", boot.program));
        }
        let mut firmware = None;
        for (i, file) in boot.firmware.iter().enumerate() {
            match state.firmware.get(file) {
                Some(path) if i == 0 => firmware = Some(path.as_path()),
                Some(_) => {}
                None => return fail(format!("{file} not found, see check firmware")),
            }
        }
        let root = match root {
            Ok(root) => root,
            Err(e) => return fail(format!("repository root unknown: {e}")),
        };
        let rel = format!("target/doctor/{}.log", boot.name);
        let started = Instant::now();
        let found = run_one(
            boot.program,
            &command(boot, firmware, mac_arm64),
            boot.marker,
            Duration::from_secs(boot.deadline_secs),
            &root.join(&rel),
        );
        match found {
            Ok(true) => Line::new(
                Status::Ok,
                C,
                boot.name,
                format!(
                    "\"{}\" after {:.1} s",
                    boot.marker,
                    started.elapsed().as_secs_f32()
                ),
            ),
            Ok(false) => fail(format!(
                "no \"{}\" within {} s, log {rel}",
                boot.marker, boot.deadline_secs
            )),
            Err(e) => fail(format!("{e}, log {rel}")),
        }
    }));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qemu::tests::{PGREP, Pgrep, none, recording, reply, temp};
    use std::path::PathBuf;

    fn row(name: &str) -> &'static Boot {
        BOOTS.iter().find(|b| b.name == name).expect(name)
    }

    fn joined(name: &str, mac: bool) -> String {
        let b = row(name);
        command(b, b.firmware.first().map(|_| Path::new("/fw/file.fd")), mac).join(" ")
    }

    fn common_text(name: &str) -> String {
        format!("-nographic -monitor none -no-reboot -m 256M -nic none -name xtask-doctor-{name}")
    }

    #[test]
    fn row_x86_64_bios() {
        let b = row("x86_64-bios");
        assert_eq!(
            (b.program, b.marker, b.deadline_secs),
            ("qemu-system-x86_64", "SeaBIOS", 20)
        );
        assert_eq!(joined("x86_64-bios", true), common_text("x86_64-bios"));
    }

    #[test]
    fn row_x86_64_uefi() {
        let b = row("x86_64-uefi");
        assert_eq!(
            (b.program, b.marker, b.deadline_secs, b.firmware),
            (
                "qemu-system-x86_64",
                "UEFI Interactive Shell",
                60,
                &["edk2-x86_64-code.fd"][..]
            )
        );
        assert_eq!(
            joined("x86_64-uefi", true),
            format!(
                "{} -M q35 -drive if=pflash,format=raw,readonly=on,file=/fw/file.fd",
                common_text("x86_64-uefi")
            )
        );
    }

    #[test]
    fn row_aarch64_uefi_uses_hvf_on_mac_and_tcg_elsewhere() {
        let b = row("aarch64-uefi");
        assert_eq!(
            (b.program, b.marker, b.deadline_secs, b.firmware),
            (
                "qemu-system-aarch64",
                "UEFI firmware",
                30,
                &["edk2-aarch64-code.fd"][..]
            )
        );
        assert_eq!(
            joined("aarch64-uefi", true),
            format!(
                "{} -M virt -cpu host -accel hvf -bios /fw/file.fd",
                common_text("aarch64-uefi")
            )
        );
        assert_eq!(
            joined("aarch64-uefi", false),
            format!(
                "{} -M virt -cpu max -accel tcg -bios /fw/file.fd",
                common_text("aarch64-uefi")
            )
        );
    }

    #[test]
    fn row_riscv64_opensbi() {
        let b = row("riscv64-opensbi");
        assert_eq!(
            (b.program, b.marker, b.deadline_secs),
            ("qemu-system-riscv64", "OpenSBI v", 20)
        );
        assert_eq!(
            joined("riscv64-opensbi", true),
            format!("{} -M virt -bios default", common_text("riscv64-opensbi"))
        );
    }

    #[test]
    fn row_riscv64_uefi() {
        let b = row("riscv64-uefi");
        assert_eq!(
            (b.program, b.marker, b.deadline_secs, b.firmware),
            (
                "qemu-system-riscv64",
                "UEFI v",
                60,
                &[
                    "edk2-riscv-code.fd",
                    "opensbi-riscv64-generic-fw_dynamic.bin"
                ][..]
            )
        );
        assert_eq!(
            joined("riscv64-uefi", true),
            format!(
                "{} -M virt -drive if=pflash,unit=0,format=raw,readonly=on,file=/fw/file.fd",
                common_text("riscv64-uefi")
            )
        );
    }

    #[test]
    fn every_boot_has_no_network_and_a_name_tag() {
        for boot in &BOOTS {
            let args = command(
                boot,
                boot.firmware.first().map(|_| Path::new("/fw/f.fd")),
                true,
            );
            let at = args.iter().position(|a| a == "-nic").expect("-nic");
            assert_eq!(args[at + 1], "none", "{}", boot.name);
            let at = args.iter().position(|a| a == "-name").expect("-name");
            assert_eq!(args[at + 1], format!("xtask-doctor-{}", boot.name));
        }
    }

    #[test]
    fn the_sweep_runs_even_when_every_boot_prerequisite_failed() {
        let dir = temp("sweep-prereq");
        let r = recording(Ok(reply(true, 0, PGREP)), false);
        let lines = check(&State::default(), &Ok(dir), true, &r);
        assert_eq!(lines.len(), BOOTS.len() + 3);
        assert_eq!(lines[0].status, Status::Warn);
        assert!(lines[3..].iter().all(|l| l.status == Status::Fail));
    }

    #[test]
    fn boots_whose_prerequisite_failed_fail_naming_it_and_run_nothing() {
        let dir = temp("prereq");
        let lines = check(&State::default(), &Ok(dir.clone()), true, &Pgrep(none()));
        assert_eq!(lines.len(), BOOTS.len());
        for (line, boot) in lines.iter().zip(&BOOTS) {
            assert_eq!(line.status, Status::Fail, "{line}");
            assert_eq!(line.item, boot.name);
            assert!(
                line.detail.contains("host-tools") || line.detail.contains("firmware"),
                "{line}"
            );
        }
        assert!(
            !dir.join("target").exists(),
            "a boot ran and made its log directory"
        );
        let no_root = check(
            &State::default(),
            &Err("no git".into()),
            true,
            &Pgrep(none()),
        );
        assert!(no_root.iter().all(|l| l.status == Status::Fail));
    }

    const FW_FILES: [&str; 4] = [
        "edk2-x86_64-code.fd",
        "edk2-aarch64-code.fd",
        "edk2-riscv-code.fd",
        "opensbi-riscv64-generic-fw_dynamic.bin",
    ];

    /// Only the non-x86 QEMUs are usable, so no real QEMU can start.
    fn non_x86_state(files: &[&'static str]) -> State {
        State {
            qemu_aarch64: true,
            qemu_riscv64: true,
            firmware: files
                .iter()
                .map(|f| (*f, PathBuf::from("/fw").join(f)))
                .collect(),
            ..State::default()
        }
    }

    const NON_X86: [&str; 3] = ["aarch64-uefi", "riscv64-opensbi", "riscv64-uefi"];

    #[test]
    fn firmware_boots_without_firmware_fail_naming_check_firmware_and_create_nothing() {
        let dir = temp("no-firmware");
        let lines = check(&non_x86_state(&[]), &Ok(dir.clone()), true, &Pgrep(none()));
        assert_eq!(lines.len(), BOOTS.len());
        for name in NON_X86 {
            let l = lines.iter().find(|l| l.item == name).unwrap();
            assert_eq!(l.status, Status::Fail, "{l}");
            assert!(l.detail.contains("check firmware"), "{l}");
        }
        for name in ["x86_64-bios", "x86_64-uefi"] {
            let l = lines.iter().find(|l| l.item == name).unwrap();
            assert!(l.detail.contains("check host-tools"), "{l}");
        }
        assert!(
            !dir.join("target").exists(),
            "a boot made its log directory"
        );
    }

    #[test]
    fn riscv64_uefi_needs_opensbi_too() {
        let dir = temp("riscv-uefi-fw");
        let state = non_x86_state(&["edk2-riscv-code.fd"]);
        let lines = check(&state, &Ok(dir.clone()), true, &Pgrep(none()));
        let l = lines.iter().find(|l| l.item == "riscv64-uefi").unwrap();
        assert_eq!(l.status, Status::Fail, "{l}");
        assert!(
            l.detail.contains("opensbi-riscv64-generic-fw_dynamic.bin")
                && l.detail.contains("check firmware"),
            "{l}"
        );
        assert!(!dir.join("target").exists());
    }

    #[test]
    fn with_firmware_present_an_unknown_root_fails_naming_it() {
        let lines = check(
            &non_x86_state(&FW_FILES),
            &Err("no git".into()),
            true,
            &Pgrep(none()),
        );
        for name in NON_X86 {
            let l = lines.iter().find(|l| l.item == name).unwrap();
            assert_eq!(l.status, Status::Fail, "{l}");
            assert!(l.detail.contains("repository root unknown"), "{l}");
            assert!(l.detail.contains("no git"), "{l}");
        }
    }
}
