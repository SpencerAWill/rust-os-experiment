# ADR 0006: The test strategy and the `unsafe` policy

Status: Accepted (2026-12-06), in [chunk 013](../chunks/013-test-strategy-unsafe-policy/spec.md) ([#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5)). Supersedes [ADR 0002](0002-unsafe-policy-undecided.md). Evidence: [`testing-and-unsafe/`](../research/testing-and-unsafe/README.md) ("the note" below) and the spike [`spikes/testing/`](../../spikes/testing/README.md).

Annotation (2026-12-13): the crate layout, the seam between logic and hardware and the lint shape per crate (decisions 1, 2 and 6) are decided in [ADR 0010](0010-crate-and-workspace-layout.md); no decision here changes.

## In plain words

Kernel code needs `unsafe`. This ADR says where it may live (a few named modules, every other module forbids it), what each use must say (a `SAFETY` comment), and what checks it. It also says how kernel code is tested: logic on the host, whole boots under QEMU in CI on all three architectures, judged by a line on the serial port, with a timeout. With it, kernel code may be written.

## Context

M2 (the boot skeleton, "tested headless in CI") and every later crate depend on this, and until now AGENTS.md forbade kernel code. The goals and scenarios are [ADR 0003](0003-goals-and-minimum-hardware.md)'s, the privilege model [ADR 0004](0004-privilege-model.md)'s, and the boot paths and the stable toolchain [ADR 0005](0005-boot-path-and-toolchain.md)'s. The maintainer decided the policy's shape in the brainstorm ([spec §4.1](../chunks/013-test-strategy-unsafe-policy/spec.md)); the note and the spike supply the exact rules.

## Decision

### The `unsafe` rules

1. **Confined.** `unsafe` code lives only in named modules. Every other module of every kernel crate is free of it. There is no mandatory safe-wrapper crate; where the confined modules sit in the crate layout is [#8](https://github.com/SpencerAWill/rust-os-experiment/issues/8)'s.
2. **The lint shape** (note §1.4; measured on scratch crates; the spike trials it, note §1.4):
   - A crate with no `unsafe` has `#![forbid(unsafe_code)]` at its root.
   - A crate with confined modules has `#![deny(unsafe_code)]`, `#![deny(unsafe_op_in_unsafe_fn)]` and `#![deny(clippy::missing_safety_doc)]` at its root (rustc leaves the second at its default, a warning, and clippy leaves the third at a warning, so each crate sets them) and `#[allow(unsafe_code)]` on each named module and on nothing smaller. `forbid` cannot be relaxed per module (it is error E0453), so it is not used on a module that holds a confined one; a module-level `#![forbid(unsafe_code)]` on a safe module is allowed and encouraged (case (d), the spike's `ring`).
   - `unsafe_code` is **not** set in `[workspace.lints]` by this ADR. A crate's `[lints]` table cannot both inherit the workspace table and set its own `unsafe_code` (case (i)), but a source attribute can: a workspace `deny` with `#![forbid]` and `#[allow]` in source builds, and a crate that inherits the table but forgets its root attribute is still denied (note §1.4, log "workspace lint check re-run"). A crate that does not set `[lints] workspace = true` gets no workspace level at all, so rule 15's check would also have to check that each crate inherits the table. Which of the two to use is left to the chunk that adds rule 15's check; until then each crate states its level in its source.
   - `unsafe_code` also flags `no_mangle`, `export_name`, `link_section`, `global_asm!`, `unsafe fn`, `unsafe trait`, `unsafe impl` and `unsafe extern`, so the entry code and the assembly live in an allowed module too (note §1.3, §1.4).
   *(Annotation, 2026-12-14: the four crates carry this shape, `forbid` in `abi` and `kernel`, `deny` in `hw` and `kernel-image`, checked by `cargo xtask check-unsafe` ([chunk 019](../chunks/019-workspace-skeleton/spec.md), #111). The inheritance check was chosen over an `unsafe_code` entry in `[workspace.lints]`, which stays out of the table.)*
3. **`SAFETY` comments.** Every `unsafe` block and `unsafe impl` has a `// SAFETY:` comment stating the invariant that makes it sound (`clippy::undocumented_unsafe_blocks`, already denied in the workspace). Every `unsafe fn` has a `# Safety` section saying what the caller must guarantee. `clippy::missing_safety_doc` checks only exported `unsafe fn` by default (measured, log "stage 5 round 3 reviews"), so a private one is left to review unless `check-private-items = true` is set in `clippy.toml`; rule 15's chunk decides that. With `unsafe_op_in_unsafe_fn` denied (rule 2), each unsafe operation in an `unsafe fn` has its own block and comment.
   *(Annotation, 2026-12-14: `crates/clippy.toml` sets `check-private-items`, so `clippy::missing_safety_doc` also applies to private `unsafe fn` in the four crates ([chunk 019](../chunks/019-workspace-skeleton/spec.md), #111).)*
4. **Review.** `review-security` checks each diff that adds or changes `unsafe` against these rules; a new `allow(unsafe_code)` is named in the pull request.
5. **Spikes** under `spikes/` stay exempt from rules 1 to 4: they are throwaway and outside the workspace. They may use `unsafe` and nightly. The spike of this chunk follows the rules as a trial.

### Checking

6. **Host tests.** The architecture-independent core (capability tables, accounting, scheduling decisions, parsing boot data from fixtures, page-table encoding as values) and the confined `unsafe` modules, against stand-ins for devices, are unit tests of `no_std` library crates under the `std` harness, run by `cargo xtask test` (note §2.1 to §2.3). The booted `no_main` binary is kept out of host test runs: with a `#[panic_handler]` it fails `cargo test --tests` with E0152 (note §2.2, measured on the spike).
7. **Miri** runs on the host tests of the confined modules, on a **pinned nightly** toolchain (the spike used `nightly-2026-11-12`). Nightly is allowed for host-side checking tools only; the core builds on stable ([ADR 0005](0005-boot-path-and-toolchain.md) decision 6). Miri rejects inline assembly, so the assembly is tested only under QEMU (note §2.4).
8. **Kani** is tried on host-runnable core logic when the first M3 chunk with such logic lands. It was not installed here, so this is unverified (note §2.5). The policy names Kani and Miri as checks, not as a requirement for proofs ([goals-and-hardware §1](../research/goals-and-hardware/1-goals-and-trust.md#1-goals-and-trust) commits to none). `loom` and Shuttle are the tools for host-runnable concurrent pieces (note §2.6).

### QEMU boot tests

9. **CI runs headless boots on x86_64, aarch64 and riscv64 under TCG**, with serial output on stdio, no display and a deadline that kills a hung run. HVF is a local extra on aarch64 (note §3.7, §3.8).
10. **The verdict is the serial marker, not QEMU's exit status.** A test passes when its success line appears before the deadline. Measured on QEMU 11.1.3 under TCG, the exit status cannot carry the verdict: PSCI and SRST end the machine with status 0 on a failure too, and an x86_64 triple fault under `-no-reboot` exits 0 (on `-M pc`; note §3.9, §4.4, log "step 6 x86_64 triple fault"). A failing test prints its failure and ends the machine through its exit mechanism; the runner reports `FAIL` when the marker is absent.
11. **Machines and exit mechanisms** (note §3.2 to §3.6; [ADR 0005](0005-boot-path-and-toolchain.md) fixes the boot paths):

    | Architecture | Machine and boot | Test exit |
    |---|---|---|
    | aarch64 | `virt`, `gic-version=3`, `-kernel` | PSCI `SYSTEM_OFF` (no failure code). Semihosting `SYS_EXIT` gives one; it is TCG-only and the runner must pass `-semihosting`, so it is an option M2's tooling chunk may take |
    | riscv64 | `virt`, `-bios default` (OpenSBI), `-kernel` | SBI `SRST` for a pass. A failure code needs a direct write to the `virt` test finisher, which OpenSBI's region table suggests S-mode may do (unverified) |
    | x86_64 | `q35`, Limine from UEFI (EDK2 as pflash) or BIOS | `isa-debug-exit` (unverified) |

    The test-exit device or call exists in test builds only, so the core trusts no test hook in any other build.
12. **Debugging.** Serial first: `PanicInfo::location()` prints file and line with no unwinding (all five target specs are `panic-strategy: abort`). GDB through QEMU's gdbstub ran on aarch64 and riscv64 (note §4.1 to §4.3). `-d int,cpu_reset` with `-no-reboot` explains an x86_64 triple fault (note §4.4).
13. **Record and replay and TCG plugins are options, not requirements.** Replay worked on riscv64 and needs single-threaded TCG; it is for replaying a failing run, not the CI default (note §4.6). Plugins need a QEMU built from source and no test needs one (note §4.7).

### What CI enforces

14. **Now:** `clippy::undocumented_unsafe_blocks` is denied in `[workspace.lints.clippy]`, and `cargo xtask test` runs host tests. Nothing in CI starts QEMU today (note §3.8).
   *(Annotation, 2026-12-15: no longer true: the `boot` jobs of [chunk 023](../chunks/023-headless-boot-tests-ci/spec.md), #115, run `cargo xtask run --arch <a>` and `--panic` under QEMU on each architecture; decision 15's boot-jobs item is done by them.)*
15. **Later, each by the chunk named** (a new check is a stop-and-ask for that chunk, as [AGENTS.md](../../AGENTS.md) says of CI-enforced policy):
    - a check that lists every `allow(unsafe_code)` against an approved list, and that each kernel crate carries rule 2's attribute: M2's build-and-run tooling chunk, with the first kernel crate;
    - Miri on the host tests of confined modules: the first chunk that adds a confined `unsafe` module with host tests, at the earliest M2's serial chunk (note §5.2);
    - the headless boot jobs on three architectures, their QEMU install and timings: M2's CI chunk (note §3.8);
    - the runner changes the boots need (drives, pflash, `-device`, a wait for QEMU's exit, `-gdb`, `-icount`, `-semihosting`): M2's tooling chunk.
   *(Annotation, 2026-12-14: the first item is done by `cargo xtask check-unsafe` ([chunk 019](../chunks/019-workspace-skeleton/spec.md), #111): it checks each member's lint attributes and lists every `allow(unsafe_code)` against the approved list in `xtask/src/check_unsafe.rs`. The boot-jobs item is done by chunk 023 (annotation under decision 14); the rest stay with the chunks named.)*

## Consequences

- **Kernel code may be written.** AGENTS.md and CONTRIBUTING.md now link this ADR in place of the ban.
- **Effect on the scenarios** (ADR 0003's rule; note §5.4): no scenario and no role-2 goal is ruled out. Confinement and hardware-free logic keep later proof tools open without committing to them. S1 is covered by host tests, QEMU boots and the failure exit; S3 and S4 are covered for correctness only, since QEMU shows no performance and no real memory ordering.
- **Given up:**
  - Any performance claim and any check of real multicore ordering until a board exists (note §4.9).
  - Using QEMU's exit status alone as a verdict (rule 10).
  - A mandatory safe-wrapper crate (Asterinas OSTD's shape); confinement by module is lighter and the layout stays #8's.
  - Comments-only `unsafe` (Theseus's prose rule drifts: four of its `applications/` crates contain `unsafe`, note §1.2).
- **Cost of changing later:** the lint shape is attributes and crate boundaries; an exit mechanism is a few lines of test-only code and a runner flag; adding Miri or Kani to CI is a tool step. Dear: adding a seam between logic and hardware to code written without one, and adding confinement to `unsafe` scattered through a crate (note §5.4).
- **Verification owed.** [Note §5.3](../research/testing-and-unsafe/5-items-and-fit.md#53-claims-left-unverified-and-who-verifies-them) lists U1 to U19, each with what was tried and the chunk that verifies it. The ones this ADR leans on: a failure code on riscv64 under OpenSBI (U6) and `isa-debug-exit` (U7) by M2's tooling chunk; Limine booting headless (U8) by the same chunk, as [ADR 0005](0005-boot-path-and-toolchain.md) decision 9 says; the CI install and timings (U11) by M2's CI chunk; Kani (U2) by the first M3 chunk with host-testable core logic.
- **Open, with a named place:** the crate layout and the seam between logic and hardware ([#8](https://github.com/SpencerAWill/rust-os-experiment/issues/8)); the call ABI ([#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6)) and the interposition point ([#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7)), which this ADR does not choose.
- **Not decided here:** whether kernel code may depend on external crates. [ADR 0001](0001-licence-and-originality.md) said it is decided with the `unsafe` policy, but the spec and the note did not take it up. Until it is decided, kernel crates add no dependency beyond what the workspace already has; the maintainer decides where it is settled (an amendment to this chunk or a follow-up issue).

*(Annotation, 2026-12-14: "Not decided here: whether kernel code may depend on external crates" is settled by [ADR 0011](0011-external-crate-dependencies.md), which replaces the interim ban and counts a dependency's `unsafe`.)*
