# Testing and `unsafe`: 3. QEMU boot tests per architecture

Status: Draft (2026-12-06). Reference: not a decision. A part of [the testing and `unsafe` note](README.md).

## 3. QEMU boot tests per architecture

QEMU here is 11.1.3 for all three system emulators (measured here, log "step 5 versions"). QEMU documents and source are cited at tag `v11.1.3`, OpenSBI at `v1.8.1` and Limine at `v12.11.2`, each read on 2026-12-06 (log "step 5 QEMU source read", "step 5 OpenSBI", "step 5 Limine"). The spike's QEMU runs are in commit `ac7ea934` (log "step 2 runs", whose "on e035717 plus the working tree" is corrected by log "Miri ran"); its code was unchanged through step 6 (log "step 5 versions"); the stage 5 fix round then changed every spike source file (the lint shape, state checks, `WordReg`), so these runs are of the earlier code and the stage 5 runs (log "stage 5 fix round 1") are of the later. Nothing was booted by hand for this part.

### 3.1 How a run is driven, captured and bounded today

- **Serial capture.** Every boot the runner starts gets `-nographic -monitor none -no-reboot -m 256M -nic none`, and `cargo xtask spike run` adds `-name` and `-kernel <elf>` ([`xtask/src/qemu.rs`](../../../xtask/src/qemu.rs), `COMMON`; [`xtask/src/spike.rs`](../../../xtask/src/spike.rs), `qemu_args`; log "step 5 repository read"). With `-nographic` "the emulated serial port is redirected on the console and muxed with the monitor (unless redirected elsewhere explicitly)" ([QEMU `qemu-options.hx` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/qemu-options.hx), `-nographic`), and `-monitor none` takes the monitor off it (same file). The runner reads QEMU's stdout and stderr through one pipe and copies every byte to a log file (`qemu.rs`, `run_one_in`, `wait_for_marker`; log "step 5 repository read").
- **Pass or fail.** A run passes when its marker appears in that stream; then the runner kills QEMU (`qemu.rs`, `run_one_in`, whose `ChildGuard` kills and reaps the child). It fails when the deadline passes or the stream ends without the marker (`wait_for_marker`: "`Ok(false)` on the deadline or on end of input without the marker"). So the runner observes the marker, never QEMU's exit status (same functions; log "step 5 repository read").
- **Timeout.** Each run names `deadline_secs`, 1 to 300 ([`xtask/src/spike/metadata.rs`](../../../xtask/src/spike/metadata.rs)); the spike uses 20 s ([`spikes/testing/Cargo.toml`](../../../spikes/testing/Cargo.toml)). `-no-reboot` means "Exit instead of rebooting" (`qemu-options.hx` at v11.1.3), so a guest reset ends the run instead of looping.
- **The misleading message.** A failed run prints `FAIL spike <topic>/<run>: no "<marker>" within <deadline> s` also when QEMU ended early (`spike.rs`, the `FAIL` line; log "surprise The runner's FAIL text"). The spike's three failure runs each printed `within 20 s`, yet `--arch riscv64` took 0.59 s and `--arch aarch64` 0.44 s in total, so the machine had ended itself; the stub that cannot exit took its full 10 s (log "step 2 runs", "step 2 test first"). The elapsed time is the only way to tell the two apart through the runner today.

### 3.2 Machine and exit mechanism per architecture

| Arch | Machine (ADR 0005 path) | Pass | Fail | Failure code reaches QEMU? | Run here |
|---|---|---|---|---|---|
| aarch64 | `virt`, option C, `-kernel` ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decision 2) | PSCI `SYSTEM_OFF` over `hvc` | the same call, marker withheld | no (§3.3) | `ok` and `FAIL` as designed, TCG, `-cpu max` (log "step 2 runs", on the code before f888575; the later code, log "stage 5 fix round 1") |
| aarch64 | same, with `-semihosting` | Arm semihosting `SYS_EXIT`, `ADP_Stopped_ApplicationExit`, status 0 | the same, non-zero status | yes, by the specification (§3.3) | not run: the runner refuses the flag (§3.3) |
| riscv64 | `virt`, `-bios none`, M-mode | test finisher word `0x5555` | `(1 << 16) \| 0x3333` | by QEMU's source, code 1 (§3.4) | `ok` and `FAIL`, TCG, `-cpu rv64,h=false` (log "step 2 runs", on the code before f888575; the later code, log "stage 5 fix round 1") |
| riscv64 | `virt`, `-bios default` (OpenSBI), S-mode, option C (ADR 0005 decision 2) | SBI SRST shutdown, reason 0 | SRST shutdown, reason 1 ("system failure") | no, by source (§3.4) | `ok` and `FAIL`, TCG (log "step 2 runs", on the code before f888575; the later code, log "stage 5 fix round 1") |
| x86_64 | `q35` or `pc`, Limine from UEFI or BIOS (ADR 0005 decision 3) | `isa-debug-exit` port write | the same, another value | yes, as `(value << 1) \| 1` by source (§3.5) | not run: no x86_64 runs in the runner, and `-device` is refused (§3.5) |

The `ok` runs show that the guest printed the marker after checking the state it read; they do not test the pass exit, because the runner stops at the marker. The exit statuses of the pass and failure exits were measured by hand outside the runner (§3.9, log "step 6 QEMU exit status by hand" and "stage 5 riscv64 hand runs").

Shared by all three: the serial marker protocol of §3.1. *Reasoning:* the marker is the one signal that works through the runner as it is on every row, so it stays the pass condition, and the exit mechanism's job is to end the machine promptly on failure (which the spike showed for the measured rows, §3.1).

### 3.3 aarch64: PSCI has no failure code; semihosting does

- In QEMU, `SYSTEM_OFF` (function id `0x84000000` + 8) requests a guest shutdown with no exit code, both under TCG and HVF ([`target/arm/tcg/psci.c`](https://github.com/qemu/qemu/blob/v11.1.3/target/arm/tcg/psci.c) and [`target/arm/hvf/hvf.c`](https://github.com/qemu/qemu/blob/v11.1.3/target/arm/hvf/hvf.c) at v11.1.3, the `SYSTEM_OFF` case; `target/arm/kvm-consts.h`; log "step 5 QEMU source read"). The spike's fail run therefore uses the same call and differs only by the withheld marker; `SYSTEM_RESET` would reboot instead (log "aarch64 failure code"). That `SYSTEM_OFF` takes no status argument in Arm's PSCI specification (DEN0022, which QEMU's source names as "ARM DEN 0022D.b") is *unverified*: the document is not in `reference/text/` and Arm's page returned no text (log "step 5 Arm semihosting specification").
- Arm's semihosting `SYS_EXIT` (0x18), called with `HLT #0xF000` on A64, takes a reason and a subcode; with `ADP_Stopped_ApplicationExit` the subcode "is an exit status code", and "A simulator receiving this request must notify a connected debugger, if present, and then exit with the specified status" ([Arm semihosting specification, release 2026Q3](https://github.com/ARM-software/abi-aa/blob/main/semihosting/semihosting.rst), "SYS_EXIT (0x18)", "Entry (64-bit)"; log "step 5 Arm semihosting specification"). QEMU lists Arm among its semihosting targets and says test suites use it "to exit test code while reporting the success state" ([QEMU `docs/about/emulation.rst` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/docs/about/emulation.rst), "Semihosting").
- Its limits, from the same QEMU sources: "Semihosting is only available using TCG emulation", so it does not work under HVF (`emulation.rst`, "Semihosting"); it "inherently bypasses any isolation there may be between the guest and the host" (same section), and `-semihosting` "allows guest direct access to the host filesystem, so should only be used with a trusted guest OS" (`qemu-options.hx`, `-semihosting`).
- The spike runner's allowlist is `-M`, `-machine`, `-cpu`, `-accel`, `-smp`, `-m` and `-bios`, so `-semihosting` cannot be passed today (`metadata.rs`, `QEMU_FLAGS`; log "step 5 repository read"). Semihosting was not tried (log "aarch64 failure code").

*Reasoning:* aarch64 tests have two honest choices: keep the marker as the only verdict and PSCI as the way to end the run (works under TCG and HVF, no failure code), or add semihosting for a failure code under TCG only, as a test-build-only exit whose host access is acceptable for code the project wrote itself. Either way the marker stays, since HVF runs cannot use semihosting.

### 3.4 riscv64: the finisher carries a code, SRST through OpenSBI does not

- QEMU's `virt` test device sits at `0x100000` and is created on every `virt` machine; the devicetree describes it as `sifive,test1`, `sifive,test0`, `syscon`, with a `syscon-poweroff` node whose `value` is the pass word and a `syscon-reboot` node with the reset word ([`hw/riscv/virt.c` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/hw/riscv/virt.c); log "step 5 QEMU source read").
- A write's low 16 bits select fail (`0x3333`), pass (`0x5555`) or reset (`0x7777`), and its high 16 bits are the code passed to QEMU's shutdown ([`hw/misc/sifive_test.c`](https://github.com/qemu/qemu/blob/v11.1.3/hw/misc/sifive_test.c), `include/hw/misc/sifive_test.h`, at v11.1.3). QEMU exits with that code when it is non-zero, and otherwise with success unless `-action panic=exit-failure` is set for a guest-panic cause ([`system/runstate.c` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/system/runstate.c); `-action` in `qemu-options.hx`, default `panic=shutdown`). *Reasoning* from these two files: a fail word with a zero code would leave QEMU's status at success, which is why the spike's fail word carries code 1 (`spikes/testing/src/riscv64.rs`, header).
- Under `-bios default` the core is in S-mode and asks OpenSBI to shut down through the SRST extension, `sbi_system_reset(reset_type, reset_reason)`, type `0x0` "Shutdown", reason `0x0` "No reason" or `0x1` "System failure" (`riscv-sbi` 3.0, ratified 2025-07-16, Chapter 10, Tables 26 and 27). OpenSBI v1.8.1 listed `srst` among its extensions here and the SRST runs ended the machine (log "step 2 runs"). OpenSBI's reset drivers are `atcwdt200`, `gpio`, `htif`, `rpmi`, `sg2042_hwmon_mcu`, `sunxi_wdt` and `syscon`, and the `syscon` poweroff ignores `reason` and writes the node's `value` (log "step 5 OpenSBI"; [`lib/utils/reset/fdt_reset_syscon.c` at v1.8.1](https://github.com/riscv-software-src/opensbi/blob/v1.8.1/lib/utils/reset/fdt_reset_syscon.c)). *Reasoning* from that and `virt.c`, whose `syscon-poweroff` node is the one of these that `virt` describes: an SRST shutdown with "system failure" becomes the pass word, so QEMU would exit with success; unverified by a run (log "surprise step 5").
- OpenSBI's region table here shows the finisher page `0x100000-0x100fff` readable and writable from S and U mode, so S-mode may write the finisher directly; not tried (log "riscv64 `-bios default`").

*Reasoning:* on the path ADR 0005 fixes for M2 (`-bios default`), a test kernel that wants a failure code writes the finisher with a non-zero code instead of calling SRST; SRST remains the portable shutdown for real boards, where no finisher exists. Both choices need M2's tooling chunk to run them and read QEMU's status (§3.8).

### 3.5 x86_64: `isa-debug-exit` and Limine headless

- QEMU's `isa-debug-exit` device turns any write to its port into a shutdown with code `(value << 1) | 1`; its port is the `iobase` property, default `0x501`, width `iosize`, default 2 ([`hw/misc/debugexit.c` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/hw/misc/debugexit.c); log "step 5 QEMU source read"). *Reasoning* from that formula: QEMU's status is always odd, so a test runner maps one chosen value to pass rather than reading status 0 as pass. No QEMU document describing the device was found in the files read; this rests on the source. Not run.
- The device exists only when the command line adds it with `-device isa-debug-exit,...` (same file: a device type, not part of the machine). *Reasoning:* this answers how a test hook is kept out of other builds on x86_64: the production command line has no such device, and a test-only module in the core writes the port. On riscv64 the finisher is always present (§3.4), so there the guard is the core's build, not the machine.
- ADR 0005 boots x86_64 through Limine from UEFI or BIOS (decision 3). QEMU's `-kernel` refuses a bare 64-bit ELF ([boot-path §2.3](../boot-path/2-bootloaders.md#23-option-c-a-bare-elf-and-qemu--kernel)). A headless Limine test boot therefore needs, by [boot-path §5.4 and §5.5](../boot-path/5-linker-scripts-and-images.md#54-disk-images-on-macos): a FAT volume (an image, or QEMU's `fat:` directory) with Limine's EFI program, `limine.conf` and the core, passed as `-drive`; EDK2 given as pflash for UEFI ([dev-environment §2](../dev-environment.md#2-qemu-on-this-mac), "The x86 UEFI image must be pflash"), or SeaBIOS for a BIOS boot after `limine bios-install`.
- Limine's own options for an unattended boot: `timeout: 0` boots the selected entry "instantly, without showing the menu", and `serial: yes` enables "serial I/O for the bootloader", whose baud-rate option is "BIOS only, ignored with Limine UEFI" ([Limine `CONFIG.md` at v12.11.2](https://github.com/Limine-Bootloader/Limine/blob/v12.11.2/CONFIG.md), "Miscellaneous"; log "step 5 Limine"). Both firmware images already print to serial under `-nographic` here (SeaBIOS and EDK2 smoke boots, [dev-environment §2](../dev-environment.md#2-qemu-on-this-mac), "Firmware and smoke boots").
- None of this was run: no Limine image has been booted here ([boot-path §2.1](../boot-path/2-bootloaders.md#21-option-a-limine)), and the spike runner boots only aarch64 and riscv64 and refuses `-drive`, `-device` and pflash ([`metadata.rs`](../../../xtask/src/spike/metadata.rs), `QEMU_FLAGS`). ADR 0005 decision 9 already names M2's build-and-run tooling chunk as the one that verifies "Limine boots here".

### 3.6 Each ADR 0005 boot path, booted headless

| Path | Command shape (*reasoning*, from the sections cited) | State |
|---|---|---|
| aarch64, option C | `-M virt,gic-version=3 -cpu <explicit> -accel tcg -kernel <elf>` plus §3.1's common flags; PSCI exit, semihosting optional (§3.3) | measured with `-M virt -cpu max`, without `gic-version=3` (log "step 2 runs"; [`spikes/testing/Cargo.toml`](../../../spikes/testing/Cargo.toml)); `gic-version=3` is ADR 0005 decision 2's and ran in the boot-path spike ([boot-path §6](../boot-path/6-what-the-spike-showed.md#6-what-the-spike-showed)) |
| riscv64, option C | `-M virt -cpu rv64,h=false -bios default -accel tcg -kernel <elf>`; SRST or a direct finisher write (§3.4) | measured (log "step 2 runs", on the code before f888575; the later code, log "stage 5 fix round 1") |
| riscv64, `-bios none` | the same with `-bios none`, M-mode; finisher | measured, but not ADR 0005's path: the core runs in S-mode ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md), Context, citing ADR 0004) |
| x86_64, option A (Limine) | `-M q35` with EDK2 as pflash (or SeaBIOS), `-drive` with the FAT volume, `-device isa-debug-exit,...`, `limine.conf` with `timeout: 0` | not run; needs runner support for drives, pflash and one device (§3.5) |
| x86_64, option B (fallback) | as option A without Limine, the own loader as `BOOTX64.EFI` | not run (ADR 0005 decision 4) |

### 3.7 TCG and HVF

- On this Mac only `qemu-system-aarch64` offers `hvf`; x86_64 and riscv64 are TCG only ([dev-environment §2](../dev-environment.md#2-qemu-on-this-mac), "Accelerators").
- Every run of this spike used `-accel tcg` (log "step 2 runs"; `Cargo.toml`); HVF was not run (log "step 2 checks"). The boot-path spike ran the aarch64 EL2 entry under both ([boot-path §2.3](../boot-path/2-bootloaders.md#23-option-c-a-bare-elf-and-qemu--kernel)).
- What differs for tests: semihosting is TCG only (§3.3); GitHub's macOS arm64 runners have no nested virtualisation ([GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), read 2026-12-06; log "step 5 GitHub"). *Reasoning:* since those runners are themselves virtual machines, HVF inside them would be nested; whether QEMU's `hvf` accelerator starts there at all is *unverified*.

*Reasoning:* TCG is the accelerator every architecture has, here and on Linux CI, so it is the one CI tests run under; HVF stays a local check on aarch64 (decision 3 of the brainstorm, which this evidence does not contradict).

### 3.8 Can CI run all three architectures on every pull request?

What exists today:

- CI runs eight jobs on `ubuntu-latest` and one on `macos-latest`; none installs or starts QEMU, and the only spike step is `cargo xtask spike check`, which builds spikes and runs `cargo deny` but boots nothing ([`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml) and [`xtask/src/spike.rs`](../../../xtask/src/spike.rs) at `90d869fd`; log "step 5 repository read"; §2.3). No job sets `timeout-minutes` (same log entry).
- `ubuntu-latest` is Ubuntu 26.04, and its image lists Cargo 1.100.0 and no QEMU ([`actions/runner-images` at `237b61ea`](https://github.com/actions/runner-images/blob/237b61eac51a84fe74d93db2fa0b93a812d3803d/images/ubuntu/Ubuntu2604-Readme.md), image 20261122.9.1; log "step 5 GitHub").
- Ubuntu 26.04 packages QEMU 10.2.1 (`qemu-system-misc` `1:10.2.1+ds-1ubuntu3.3` in resolute-updates); `qemu-system-arm` carries `qemu-system-aarch64`, and `qemu-system-riscv` carries `qemu-system-riscv64` and OpenSBI's `fw_dynamic` image (packages.ubuntu.com, read 2026-12-06; log "step 5 Ubuntu packages"). The x86_64 package and its firmware were not checked.
- The repository is public, so standard Linux runners have 4 CPUs and 16 GB (x64 and arm64) and macOS arm64 runners 3 CPUs and 7 GB; a job may run up to 6 hours, and the Free plan allows 20 concurrent jobs, 5 of them macOS ([runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners); [Actions limits](https://docs.github.com/en/actions/reference/limits); read 2026-12-06; log "step 5 GitHub").
- Locally, the spike's runs took 0.44 s in total for aarch64 (two runs) and 0.59 s for riscv64 (four runs), and the doctor's firmware boots reach their markers in 0 to 6 s ([dev-environment §2](../dev-environment.md#2-qemu-on-this-mac), "Firmware and smoke boots"; log "step 2 runs").

*Reasoning:* nothing found rules it out. Three TCG boots of a small test kernel, each bounded by a deadline of seconds, fit easily in a per-pull-request job, as one job per architecture or one job for all three. Costs to weigh: an `apt-get install` of QEMU per job (or a cache), a QEMU on CI one major version behind the 11.1.3 used here (10.2.1), so behaviour measured here must be re-measured there; and runner support for drives, pflash and one device before x86_64 can join. *Unverified* until a CI job runs it: install time, boot times on runner CPUs, and whether 10.2.1 behaves as 11.1.3 for these runs (for example the `rv64,h=false` CPU option). The chunk that adds the job is M2's build-and-run tooling chunk (ADR 0005 decision 9 names it for the Limine boot).

### 3.9 QEMU's exit status: measured for riscv64 and aarch64, unverified for x86_64

What each mechanism should make QEMU return, from the sources above. The riscv64 and aarch64 rows were then measured in step 6 (§4, log "step 6 QEMU exit status by hand"; same ELFs as the spike's runs, QEMU 11.1.3, TCG, run twice with the same result): finisher pass 0, finisher fail 1, SRST pass and fail 0 and 0, PSCI pass and fail 0 and 0. They match the table. Those runs gave QEMU's default riscv64 CPU (`rv64`, H on); the stage 5 hand runs used `-cpu rv64,h=false` and gave the same statuses, on the step 6 ELFs (log "stage 5 riscv64 hand runs") and on the rebuilt ELFs (log "stage 5 hand exit statuses"). The semihosting and `isa-debug-exit` rows are not measured.

| Mechanism | Pass | Fail | Basis |
|---|---|---|---|
| aarch64 PSCI `SYSTEM_OFF` | success | success | §3.3 |
| aarch64 semihosting `SYS_EXIT` | 0 | the given status | §3.3, Arm's specification |
| riscv64 finisher | 0 (code 0) | the code, 1 in the spike | §3.4 |
| riscv64 SRST through OpenSBI | success | success | §3.4 |
| x86_64 `isa-debug-exit` | `(v << 1) \| 1` for the pass value | the same for the fail value | §3.5 |

The runner itself still kills QEMU on the marker and returns only whether it saw it (§3.1), so a pass or fail decided by QEMU's exit status needs a runner that waits for QEMU's exit; the measurements above were by hand. M2's build-and-run tooling chunk verifies the rest and adds a runner that waits for QEMU's exit, together with `-semihosting` if the ADR chooses it for aarch64.

### 3.10 Fit, and the items this part answers

The criteria are restated in §1.5. *Reasoning:*

- **S1 and S4.** Isolation between guests is enforced by page tables and traps, which only QEMU (or hardware) exercises; per-pull-request TCG boots on three architectures are where a regression there is first seen, and a fault that hangs the guest still ends the run at the deadline (§3.1).
- **S2.** TCG is also what record and replay needs (later part); choosing TCG for CI keeps that path open.
- **S3.** Device paths under QEMU use emulated devices, not a real network card; QEMU tests show that the core drives the model, not its performance.
- **Role 1.** The marker protocol and a PSCI or finisher exit already run through the runner on two architectures with no tool change (§3.2).
- **Role 2.** A failure code from the guest is what a production test suite would want; aarch64 needs semihosting (TCG only) for it and riscv64 under OpenSBI a direct finisher write (§3.3, §3.4).
- **Trusted roles.** Role C (PSCI, OpenSBI) is in the exit path: §3.4 shows an SBI reason argument dropped by the firmware, so a test must not trust a firmware call to carry its verdict. Role A on x86_64 (Limine, EDK2) is unexercised until M2's tooling chunk boots it (§3.5).
- **Cost of changing later.** The marker protocol is the cheap, stable part; the exit mechanism per architecture is a few lines of test-only code and a runner flag, so changing it later is cheap. Adding x86_64 needs runner support for drives, pflash and a device, which is the dear step and is already owed by ADR 0005 decision 9.

Items of [open-questions row 3](../open-questions.md) this part answers: what runs under QEMU in CI and on which machines (§3.2, §3.6, §3.8); serial capture (§3.1; debugging over serial and GDB are the next part); and, from ADR 0005, how each boot path is booted headless, including Limine on x86_64 (§3.5, §3.6), with the Limine boot itself deferred to M2's build-and-run tooling chunk. Deferred with it: QEMU's exit status per mechanism (§3.9) and CI timings on GitHub's runners (§3.8).
