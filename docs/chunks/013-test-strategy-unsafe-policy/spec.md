# 013: How is kernel code tested and debugged, and what is the `unsafe` policy?

- **Status:** Implemented (PR #86, 2026-12-06)
- **Kind:** research · **Milestone:** M1 (research and architecture decisions) · **Depends on:** none (judged against [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md); constrained by [ADR 0004](../../adr/0004-privilege-model.md) and [ADR 0005](../../adr/0005-boot-path-and-toolchain.md)) · **Decides:** ADR 0006 (test strategy and `unsafe` policy), superseding [ADR 0002](../../adr/0002-unsafe-policy-undecided.md)
- **Issue:** #5, the chunk issue (the pull request closes it)
- **Estimated size:** about 700 changed lines of documents and about 300 lines of spike code (estimates, not limits)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

The question: where may `unsafe` live in kernel code and how is it checked, and how is kernel code tested and debugged (what runs on the host, what under QEMU in CI, which machines, how a failure is observed)? M2 (boot skeleton, "tested headless in CI") and every later crate depend on it, and AGENTS.md forbids kernel code until ADR 0002 is superseded. The chunk produces a cited research note, a small spike that runs the cheap-to-check claims on this Mac, and ADR 0006.

## 2. Goals and non-goals

**Goals:** a decision on the `unsafe` policy and on the test strategy, each judged against ADR 0003's goal roles and scenarios; the questions [goals-and-hardware §5](../../research/goals-and-hardware/5-measuring-and-verifying.md) left for #5 answered or deferred with a reason and a named chunk (§4.4); the policy text in AGENTS.md and CONTRIBUTING.md changed to match, so kernel code may start.

**Non-goals:**

- kernel code, the call ABI (#6), the shim (#7) and the crate layout (#8). *(main session's call)* The ADR names what it needs from the crate layout (where confined `unsafe` modules and host-testable logic live) and leaves the layout to #8;
- extending the spike runner or `cargo xtask`: *(main session's call)* the spike uses the runner as it is. Its flag allowlist ([xtask/src/spike/metadata.rs](../../../xtask/src/spike/metadata.rs)) refuses `-gdb`, `-s`, `-icount`, `-semihosting` and `-device`, so claims that need them (GDB stub, record and replay, plugins) come from QEMU's documents and are marked unverified, with the M2 chunk that verifies them named;
- a commitment to formal verification: [goals-and-hardware §1](../../research/goals-and-hardware/1-goals-and-trust.md) decided none. The policy names Kani and Miri as checks for host-runnable code, not as a requirement for proofs;
- x86_64 spike runs (the runner boots only aarch64 and riscv64); x86_64 test-exit mechanisms are researched from QEMU documents.

## 4. Reference-level design

### 4.1 Decisions made in the brainstorm

*Decided by the maintainer (2026-12-06):*

1. **`unsafe` is confined and checked.** It lives only in named modules; every block carries a `SAFETY` comment stating its invariant; every other module is free of `unsafe`; code that can run on the host is checked with Miri and Kani where the tools apply. *(main session's call)* The ADR states the exact enforcement the evidence supports (for example `#![deny(unsafe_code)]` at the crate root with `#[allow]` on the named modules, since `forbid` cannot be relaxed per module, or confinement by crate with `forbid`), without changing the confinement rule decided here. There is no mandatory safe-wrapper crate (Asterinas OSTD style): the layout is #8's.
2. **Nightly is allowed for host-side checking tools only** (Miri), pinned by date; the core stays on stable ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decision 6).
3. **QEMU in CI:** the ADR commits to headless TCG boot tests on x86_64, aarch64 and riscv64, with serial output and a pass or fail exit, bounded by a timeout; HVF is a local extra; record and replay and TCG plugins are recorded as options, not required.
4. **Scope:** note, ADR and a small spike, no `xtask/` change.

### 4.2 The research note: `docs/research/testing-and-unsafe/`

| Part | Sub-questions | Read first | Evidence that settles it |
|---|---|---|---|
| `unsafe` practice | How comparable Rust kernels confine and check it (Theseus, Asterinas OSTD, Redox, others read first); what rustc and clippy offer (`unsafe_op_in_unsafe_fn`, `undocumented_unsafe_blocks`, `forbid(unsafe_code)` per crate); what must be `unsafe` in a kernel (inline assembly, MMIO, page tables, context switch) | [dev-environment §4](../../research/dev-environment.md) (Miri, Kani, `vostd`); goals-and-hardware §2, §5; each project's own documents | A cited document per claim; a lint run logged |
| Host tests | Which logic builds and runs as host tests (the architecture-independent core: capability tables, accounting, revocation bookkeeping, scheduling decisions); `no_std` crates with a `std` test harness; nextest and doctests (what `cargo xtask test` already runs); Miri over host tests; Kani's limits (no assembly, no concurrency) | goals-and-hardware §5 "Keeping the core small and testable"; dev-environment §4 | The spike's host check (§4.3 check 1); Miri and Kani documents |
| QEMU boot tests | Per architecture: machine, how a test says pass or fail (aarch64 PSCI `SYSTEM_OFF` or semihosting; riscv64 `virt` test finisher; x86_64 `isa-debug-exit`), serial capture, timeout; TCG versus HVF; whether CI can run all three on every pull request | QEMU documentation at the version `cargo xtask doctor` reports; [dev-environment §2](../../research/dev-environment.md); ADR 0005 | The spike's runs (§4.3 check 2); QEMU documents per claim |
| Debugging | Serial first; QEMU's gdbstub (`-s -S`) with the GDB builds on this Mac; unwinding to file and line; triple fault behaviour on x86_64 (`-d int`, `-no-reboot`); panics over serial | dev-environment (GDB builds); QEMU documents | Cited documents; unverified where the runner cannot run it |
| Repeatable and concurrent runs | Record and replay (TCG only, one thread, [goals-and-hardware §5](../../research/goals-and-hardware/5-measuring-and-verifying.md)); how races and failure paths are tested (loom and Miri on host logic; fault injection under QEMU; the shim, #7, for S2); what only real hardware shows | goals-and-hardware §3.5, §5; `loom` and Miri documents | Cited documents, labelled reasoning |
| Fit | Each option against S1 to S4, role 2 and the trusted roles; cost of changing the choice later | the parts above | Cited, or labelled reasoning |

### 4.3 The spike: `spikes/testing/`

*(main session's call)* Started from [`spikes/entry-state/`](../../../spikes/entry-state/README.md). It runs two checks on the runner as it is ([lesson spikes-4](../../lessons/spikes.md): each option is named by a Cargo feature, the CPU is set explicitly, and the run checks the state it reads):

1. **Host:** *(main session's call)* a `lib` beside the single `bin` in `spikes/testing/` (the runner needs exactly one `bin` and at least one run), run on the host with `cargo test --lib`: a small `no_std` library crate with one confined `unsafe` module and safe logic, tested with `cargo test`, `cargo clippy` with `undocumented_unsafe_blocks` denied and `forbid(unsafe_code)` on the safe module, and, if a pinned nightly with the `miri` component installs here, `cargo +nightly miri test`. The booted `bin` uses the same confined `unsafe` module. Kani (`cargo kani`) is tried only if it installs without leaving the sandbox's rules; otherwise it is marked unverified. *(main session's call)* Decision 2's nightly allowance covers the nightly toolchain Kani installs for itself, as a tool, never to build the core. Shows which of the policy's checks run on this Mac and which do not (Miri's installability is not assumed: see [dev-environment §4](../../research/dev-environment.md)).
2. **QEMU pass or fail exit, aarch64 and riscv64, under TCG:** the guest prints the serial marker and then ends the machine by a mechanism that needs no extra flag: aarch64 PSCI `SYSTEM_OFF`; riscv64 the `virt` test finisher under `-bios none`, and SBI `SRST` under `-bios default` (OpenSBI, the path ADR 0005 decision 2 fixes for M2; whether S-mode reaches the finisher there is read off the run, not assumed). *(main session's call)* The runner returns only whether the marker was seen and kills QEMU when it appears (`xtask/src/qemu.rs`, `wait_for_marker`), so a run's exit status is not observable through it. The success run prints the marker; the failure run leaves it out, so the runner reports `FAIL`, which shows that the failure exit ends the machine. QEMU's own exit status is not measured: it is marked unverified, and the ADR names the chunk that verifies it (M2's build-and-run tooling chunk, which also owns a `-semihosting` flag if the ADR chooses it). PSCI `SYSTEM_OFF` carries no status, so aarch64 has no failure code without semihosting: that is a finding the note records and the ADR decides on (it MAY name semihosting for M2's aarch64 tests).

Cut order, first cut first: check 1's Miri part, then check 1, then check 2's failure-code run. Each cut is logged and states what it does not set up ([lesson spikes-2](../../lessons/spikes.md)). Over about 300 lines of Rust and assembly is a reason to cut. Each run's command and output go in `log.md`. The spike stays in the repository after the chunk.

### 4.4 Items assigned to #5

The note answers or defers, with a reason and a named chunk, each of: open-questions row 3's list (what runs on the host, what under QEMU in CI, which QEMU machines, GDB and serial, where `unsafe` may live and how it is checked, host logic as tests, record and replay, TCG plugins, verification tools, testing concurrent code and failure paths); the assignments-table rows naming #5 (*Multicore structure* testing concurrent code, *Failure and restart* testing failure paths, §5's questions left for #5); and what ADR 0005 left to #5 (how each boot path is booted headless in tests, including Limine on x86_64).

### 4.5 Decision criteria

*(main session's call)* In this order: (1) whether the policy rules out a role-2 goal or a scenario of ADR 0003, and what is given up; (2) whether M2's exit (headless tests in CI on three architectures) can be met with it; (3) whether it fits what this Mac and CI can run (the stable core, the runner's limits); (4) simplicity, since role 1 is learning.

### 4.6 ADR 0006

Records the decisions of §4.1 with what the evidence adds, the options given up and why, the exact `unsafe` rules (confinement, `SAFETY` comments, lint and `forbid` settings, review by `review-security`) and which of them CI enforces now or by which chunk. It supersedes ADR 0002 (its status line changes to `Superseded by ADR 0006`). It MUST NOT choose the crate layout (#8) or the call ABI (#6), and MUST NOT amend ADR 0003, 0004 or 0005; if the evidence needs that, the chunk stops and asks the maintainer.

## 5. Requirements

- **013-R1** The note MUST cover each part of §4.2, and each claim MUST cite a source or a logged command, or be marked unverified or reasoning.
- **013-R2** The note MUST answer or defer each item of §4.4, with a reason and a named chunk.
- **013-R3** The note MUST assess the strategy against S1 to S4, role 2 and ADR 0003's trusted roles.
- **013-R4** The spike MUST run §4.3's checks or log why one cannot run, and its `README.md` MUST say what each run showed and what it does not set up.
- **013-R5** Every "measured here" claim MUST point to a `log.md` entry with the command and output.
- **013-R6** ADR 0006 MUST be `Accepted` in the same pull request, ADR 0002 MUST read `Superseded by` ADR 0006, and `docs/adr/README.md` and `open-questions.md` row 3 and the assignments-table rows naming #5 MUST say what it settled. The roadmap changes only if an M-goal changes.
- **013-R7** AGENTS.md and CONTRIBUTING.md MUST state the new `unsafe` policy by linking ADR 0006, replacing "undecided" and "do not write kernel code before it is" ([lesson docs-1](../../lessons/docs.md), [docs-5](../../lessons/docs.md): `git grep` for "ADR 0002" and "undecided"); `spikes/README.md`, `docs/research/realities-checklist.md` and ADR 0003 to 0005's "ADR 0002 stands" lines (accepted ADRs, so annotated, not rewritten) MUST not leave a claim that the policy is undecided; `spikes/README.md` MUST keep its rule that a spike may use `unsafe` and nightly, repointed at ADR 0006: *(main session's call)* spikes are exempt from the confinement and lint rules (they are throwaway and outside the workspace); this chunk's spike follows them anyway, as a trial. AGENTS.md MUST stay under 80 lines.
- **013-R8** The spike MUST follow [spikes/README](../../../spikes/README.md) (own directory with a README, `cargo xtask spike check` passes, no code copied from other projects), and no file under `xtask/` changes.

## 6. Cross-cutting concerns

- **`unsafe`:** the ADR sets the policy. The spike's one confined `unsafe` module and its entry assembly follow it, as a trial of the rules.
- **Privilege and trust boundaries:** the policy and tests must not add trust: Miri and Kani run on the host only; the core trusts no test hook (a test-exit device is test-build only, the note says how it is kept out of other builds).
- **Architecture portability:** x86_64, aarch64 and riscv64 each need a test-exit mechanism and a machine; the note says what is shared (host tests, marker protocol) and what is per architecture.
- **Concurrency and memory ordering:** the note covers how concurrent code is tested (loom, Miri's data-race checks on host logic, TCG's limits on memory ordering). The spike is single core.
- **Interfaces and ABI:** none frozen. The pass or fail protocol between a test kernel and the runner is an interface the ADR names but leaves unfrozen.
- **Goals and scenarios (ADR 0003):** assessed in the note (§4.2, Fit); the ADR follows the "rules out" rule.
- **Hardware and specification assumptions:** QEMU at the version `cargo xtask doctor` reports, documents cited by version; `riscv-sbi` in `reference/text/` where used, cited by id, version and section ([reference/README](../../../reference/README.md#citing-a-specification)). The library has no PSCI document: PSCI claims come from Arm's published specification or QEMU's source documents, and are marked unverified until checked there.
- **Testing level:** host unit tests and QEMU under TCG; no real hardware; no CI change (the spike is built, not run, by `cargo xtask ci`).
- **Performance:** none measured.
- **Documentation:** the note, the ADR, the spike README, updates to the indexes, AGENTS.md and CONTRIBUTING.md.
- **Policy changes:** the `unsafe` policy, and the removal of AGENTS.md's ban on kernel code. A new CI check for the policy is not part of this chunk: the ADR names which checks a later chunk adds (a stop-and-ask if one appears necessary).

## 7. Alternatives considered

- **Note and ADR only.** Rejected by the maintainer: the host and QEMU-exit claims are cheap to run.
- **Spike plus a runner extension (gdb, icount, semihosting).** Rejected by the maintainer: it changes a CI-enforced tool and widens the chunk; M2's build-and-run tooling chunk can add what it needs.
- **`unsafe` with comments only, or a mandatory safe-wrapper crate.** Rejected by the maintainer in favour of confinement and checks (§4.1).

## 8. Verification

| Requirement | Verified by |
|---|---|
| 013-R1 to R3 | Review (`review-sources`, `review-spec`) of the note against its sources |
| 013-R4 | `cargo xtask spike run testing` and the host commands, output logged |
| 013-R5 | `review-docs` and lesson docs-3 |
| 013-R6, R7 | ADR and index diffs; `git grep`; `cargo xtask check-docs` |
| 013-R8 | `cargo xtask spike check`, `cargo xtask ci`, `git diff --stat` shows nothing under `xtask/` |

## 9. Done when

- [x] Note, spike, ADR 0006, the superseded ADR 0002 and the index, AGENTS.md and CONTRIBUTING.md updates are in the chunk's pull request (PR #86).
- [x] `cargo xtask ci` passes (exit 0 at be3bcd6; CI on the pull request pending).
- [x] M2 can start from the ADR: it names the test levels, the QEMU machines and exit mechanism per architecture, and the `unsafe` rules.

## 10. Open questions

None yet; the grill may add some.

## 11. Prior art and sources

Starting points, to be verified: QEMU's documentation (gdbstub, record and replay, `virt` machines); the Miri, Kani and `loom` projects; Theseus, Asterinas OSTD and Redox on `unsafe` practice; seL4 2009 §2.2 and §4.4 on testing against a hardware model (goals-and-hardware §5). Never code copied from other projects (ADR 0001).
