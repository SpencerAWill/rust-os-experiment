# 044 plan: check HS-mode and the H extension on the riscv64 boot hart

- **Status:** Historical: executed in PR #273 (2026-12-29); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Probe first, verdicts second. Steps 1 and 2 build the probe, the formatter, the image step and the `xtask` flag plumbing with a verdict that always fails ("not written yet"), so a run prints its log. Step 3 is the measurement of the spec's three unverified assumptions (§6) on that log; if one is false the chunk stops and the spec is amended with the maintainer. Only then does step 4 write the verdicts, against measured output. Documents and the ADR annotation follow, and the evidence runs come last, on the final code commit.

Choices the spec leaves open: the formatter is `kernel::hext::report(out, hstatus, hgatp_reads, hgatp_last)` taking the raw values; the asm routine returns them in a `#[repr(C)] struct HextProbe { hstatus: u64, sv39x4: u64, sv48x4: u64, sv57x4: u64, last: u64 }`. In the verdict, `hext_cause` is read from `RunFacts` as `fault_cause` is.

## 2. Steps

### Step 1: probe and formatter (R2, R6)

- [x] **Who:** builder
- **Files:** `crates/hw/Cargo.toml` (feature `test-hext`), `crates/hw/src/riscv64.rs`, `crates/kernel/src/hext.rs` (new), `crates/kernel/src/lib.rs`
- **Test first:** `kernel::hext` host tests: each of the four lines for a typical read-back set; `no` for a mode whose read-back differs; `bare=no` when the last read is nonzero; a writer that fails (`fmt::Error` is returned, not swallowed). They fail first because the module does not exist.
- **Change:** `global_asm!` routine with `norvc`: `csrr hstatus`, then for MODE 8, 9, 10 `csrw hgatp` of `MODE << 60`, `csrr hgatp`; `csrw hgatp, zero`; `csrr hgatp`. `pub fn hext_probe_address() -> usize` and `pub unsafe fn hext_probe() -> HextProbe` behind `test-hext`, with a `SAFETY` comment (runs once, boot hart, S-mode, `hgatp` is 0 on return). Nothing is written to `hgatp` but the three MODE values and 0.
- **Verify:** `cargo xtask test` passes the new tests; `cargo build -p hw --features test-hext --target riscv64gc-unknown-none-elf` and `cargo xtask check-unsafe` pass with no new entry.
- **Commit:** `feat(hw): probe hstatus and hgatp from S-mode (#127)`

### Step 2: image step and flag plumbing (R5, R7)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/Cargo.toml` (`boot-hext = ["hw/test-hext"]`), `crates/kernel-image/src/boot.rs`, `xtask/src/image.rs`, `xtask/src/targets.rs`
- **Test first:** host tests in `xtask/src/image.rs`: `--hext` parses to `Mode::Hext`; `--no-h` without `--hext` is refused; `--hext --no-h` appends `-cpu rv64,h=off` and plain `--hext` adds no `-cpu`; `--hext` on aarch64 and x86_64 is refused with the table sentence (`hext_cause` `None`); `--hext` cannot combine with `--panic`, `--fault`, `--paging`, `--entry` or `--repeat`; `build_args` for `Mode::Hext` has `--features boot-hext`; no other mode's wait markers name `hext:`. They fail first because the flag is unknown.
- **Change:** `Mode::Hext`, `RunFacts.hext_cause`, the flag, the build feature, the wait markers of §4.5 and a verdict that returns an error "hext verdict not written yet" (replaced in step 4). In `boot.rs`, on riscv64 under `boot-hext` and not `boot-fault`, `boot-panic` or `boot-entry`: print `hext: probe at 0x<addr>`, call the probe, print the report, park. On aarch64 and x86_64 the feature compiles to nothing.
- **Verify:** `cargo xtask ci --quick`, then `cargo xtask build --arch riscv64` and `cargo clippy --all-features` on all three targets as CI does (`cargo xtask ci` runs it; run it at step 4).
- **Commit:** `feat(xtask): add --hext and --no-h, and the boot-hext step (#127)`

### Step 3: measure the three assumptions (spec §6)

- [x] **Who:** main session
- **Files:** `log.toml`
- **Test first:** the assumptions are the tests: (a) the default CPU prints `hext: hstatus=`; (b) the `--no-h` run ends in `trap: riscv64 illegal instruction cause=0x0000000000000002` with `pc` equal to the probe address; (c) in the default run no trap occurs at the `hgatp` accesses, so `mstatus.TVM` is clear. Each can fail.
- **Change:** none to code. Announce, then run `cargo xtask run --arch riscv64 --hext` and the same with `--no-h` (the verdict error is expected; the log is what is read). Log each run with `cargo xtask log done`, with the commit hash (specs-4) and how each fact is known (specs-5). If any assumption is false, log a `surprise`, stop, and ask the maintainer to amend the spec.
- **Verify:** the log lines exist and show all three assumptions held, or the chunk stopped.
- **Commit:** `docs: log the H-extension assumption measurements (#127)`

### Step 4: verdicts (R1, R3, R4)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs`
- **Test first:** one test per case of R4, each from a log a naive check passes (xtask-6): missing banner; missing `cap: all checks passed`; a missing line; reordered lines; `bare=no`; `sv39x4=no`; a trap in the positive run; no trap in the negative run; a trap with another cause; a trap with another `pc`; plus a `hext: hstatus` line in the negative log, and a `hext:` line after the report. One passing log per verdict, taken from step 3's captured output (specs-10). The tests fail first because the verdict returns the placeholder error.
- **Change:** replace the placeholder with `hext_verdict(facts, log, no_h)`, mirroring `fault_verdict`: order check, last lines in the error. Remove any `expect(dead_code)` the step makes unnecessary (xtask-24).
- **Verify:** `cargo xtask ci --quick`, and the two real runs pass: `cargo xtask run --arch riscv64 --hext` and `--hext --no-h` exit 0 (announced; capped as chunk 020 §4.5).
- **Commit:** `feat(xtask): judge the --hext runs (#127)`

### Step 5: documents (R10)

- [x] **Who:** main session
- **Files:** `xtask/README.md`, `crates/kernel-image/README.md`, `book/src/running.md`, `docs/chunks/044-hs-mode-h-extension-check/summary.md`
- **Test first:** `grep -rn 'hext' xtask/README.md crates/kernel-image/README.md book/src/running.md` prints nothing before (specs-8: run it after staging).
- **Change:** list `--hext`, `--no-h` and `boot-hext` beside their siblings; fill `summary.md`.
- **Verify:** the grep prints a line in each of the three files; `cargo xtask check-docs` prints `0 problems`.
- **Commit:** `docs: list --hext, --no-h and boot-hext (#127)`

### Step 6: evidence on the final code commit (R8, R1, R3)

- [x] **Who:** main session
- **Files:** `log.toml`
- **Test first:** `cargo xtask log show --tag done` has no evidence line for the final commit.
- **Change:** announce, then run, with the chunk 020 limits: `cargo xtask run --arch riscv64 --hext`; the same with `--no-h`; `qemu-system-riscv64 --version`; the `dumpdtb` command of spec §4.6 item 2 and `dtc -I dtb -O dts`, copying cpu 0's `riscv,isa` and `riscv,isa-extensions`. Log each with its command, output and `git rev-parse --short HEAD`. If review changes code later, repeat this step on the new final commit.
- **Verify:** `cargo xtask log show --tag done` shows all four lines, each with the hash.
- **Commit:** `docs: record the H-extension runs (#127)`

### Step 7: the ADR annotation (R9)

- [x] **Who:** main session
- **Files:** `docs/adr/0005-boot-path-and-toolchain.md`
- **Test first:** `grep -n '#127' docs/adr/0005-boot-path-and-toolchain.md` prints nothing.
- **Change:** annotate decision 7 with the answer for both runs, the commands, the observed lines, the `riscv,isa` strings, and what is not shown (QEMU not hardware, no guest ran, minimum CPU unchanged, the manual gives no sentence making Sv39x4 mandatory with H). Point the "Open" bullet at it. Change nothing in decisions 1 to 6, in ADR 0003 or any status line beyond the date.
- **Verify:** `git diff main...HEAD -- docs/adr` shows only the annotation and the pointer; `cargo xtask check-docs` prints `0 problems`.
- **Commit:** `docs: answer the H-extension question in ADR 0005 (#127)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when list: CI passes; the two runs and the device-tree dump are in `log.toml` with hashes; the ADR annotation cites #127; the three documents list the flags.

## 4. Lessons

- kernel-2, kernel-3, kernel-9: followed (the probe's `unsafe` and its invariants in `hw::riscv64`, a pure formatter in `kernel`).
- xtask-6: followed (step 4 tests each case from a log a naive check passes).
- xtask-14: followed (the run uses the existing artifact path; no change).
- xtask-15: followed (the cause name is the table fact `hext_cause`).
- xtask-24: followed (step 4 removes any `expect(dead_code)`).
- docs-4, docs-10: followed (step 5 lists the flags where siblings are listed).
- specs-2, specs-11: followed (evidence is steps 3 and 6, each its own step).
- specs-4, specs-5: followed (hash and how-known in each log line).
- specs-6: followed (the grill checked the spec's claims about existing code).
- specs-10: followed (step 4's passing logs come from captured output).

## 5. Deviations

- Step 2: `crates/kernel-image/src/entry.rs` is also changed (a safe `hext_probe()` wrapper), because `kernel-image` denies `unsafe_code` outside `entry.rs`, so `boot.rs` cannot make the call.
- Step 2: `HextProbe` lives in `kernel::hext`, not `hw`, because `hw` depends on `kernel`; the asm stores five `u64` into a buffer and `hext_probe` builds the struct.
- Step 4: the mode carries the flag as `Mode::Hext { no_h: bool }`, and the positive run's wait markers end on `trap: stopped` at index 3.
- Review round 1: the simplify pass (901da75) changed `hext_verdict` after the evidence runs of step 6, so the runs are repeated on the final code commit (log).
