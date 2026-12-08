# 009: Where do the exokernel and the microkernels run?

- **Status:** Implemented (PR #73, 2026-12-06)
- **Kind:** research · **Milestone:** M1 (research and architecture decisions) · **Depends on:** none (the goals it is judged against are [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md)) · **Decides:** ADR 0004 (privilege model)
- **Issue:** #3, the chunk issue (the pull request closes it)
- **Estimated size:** about 700 changed lines of documents and about 500 lines of spike code (estimates, not limits)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

The question: in which CPU mode does the exokernel (the *core*) run on x86_64, aarch64 and riscv64, and in which do the microkernels and library OSes (*guests*) run? Everything below it depends on the answer: the call ABI (#6), the shim's placement (#7), the boot stack (#4) and all M2 and M3 code. The chunk produces a cited research note, a spike that runs both options on aarch64 and riscv64 under QEMU, and ADR 0004 recording the choice.

## 2. Goals and non-goals

**Goals:** each option assessed per architecture against ADR 0003's goal roles and scenarios S1 to S4; what QEMU on the M4 Pro can and cannot run for each; the open items ADR 0003 and [open-questions.md](../../research/open-questions.md) assign to #3 answered or deferred with a reason; a decision.

**Non-goals:**

- the boot path and toolchain (#4), the exokernel interface and call ABI (#6), the shim (#7), the `unsafe` policy (#5);
- an x86_64 spike: the spike runner boots only aarch64 and riscv64 and TCG has no `vmx` ([dev-environment](../../research/dev-environment.md#the-x86-vt-x-gap)); x86_64 is researched from manuals and measured QEMU facts. *(main session's call)* The runner is not extended;
- kernel code: the spike is throwaway and never built on ([spikes/README](../../../spikes/README.md#rules)).

## 4. Reference-level design

### 4.1 Options assessed

*(main session's call, from the issue and [architecture-landscape](../../research/architecture-landscape.md))* The note assesses at least these, per architecture, and may add or drop one with the reason:

- **A. Core in kernel mode, guests in user mode.** Ring 0 / EL1 / S-mode core; each guest a user-mode library OS (ring 3 / EL0 / U-mode) that asks the core for every mapping.
- **B. Core in virtualization mode, guests in guest kernel mode.** VMX root or SVM host / EL2 / HS-mode core; each guest kernel runs in guest kernel mode with second-stage translation (EPT, nested paging, stage 2, G-stage).
- **C. Variants,** if the evidence shows one matters: aarch64 with VHE (core at EL2 running as a host kernel), a core that is itself a guest of a hypervisor (the "ring −1" case in architecture-landscape).

### 4.2 The research note: `docs/research/privilege-model/`

| Part | Sub-questions | Read first | Evidence that settles it |
|---|---|---|---|
| Per architecture, per option | What each mode lets a guest kernel do itself (own page tables, interrupts, privileged instructions) and what must go through the core. What state the core saves. Which firmware calls the core can intercept (*authority at boot*). Whether second-stage translation, virtualization-delivered interrupts and virtualization exits exist (the three entries of [goals-and-hardware](../../research/goals-and-hardware/README.md) §4 that name #3) | goals-and-hardware §3.2 to §3.5 and §4; `reference/text/` manuals (Intel SDM, AMD APM, Arm ARM, RISC-V privileged) | A cited manual section per claim; QEMU facts from the spike or a command logged |
| What QEMU on the M4 Pro runs | For each architecture and option: TCG, HVF, nested virtualization (does HVF give a guest EL2 here?), what is unverified | [dev-environment](../../research/dev-environment.md), the spike | The spike's logged runs; a read-only query or manual for what cannot be run |
| Prior work | How seL4, Xen, Dune, Arrakis, IX, Nova or similar placed their core and what it cost | goals-and-hardware §2 first, then primary sources | A cited primary source |
| Fit | Each option against S1 to S4 and role 2 (ADR 0003): helps, hinders, rules out or neutral, with the reason; what each option makes impossible to add later | the parts above | Cited, or labelled reasoning |

### 4.3 The spike: `spikes/privilege-model/`

*(main session's call)* One binary per option's core and a minimal guest, for aarch64 and riscv64, started from [`spikes/entry-state/`](../../../spikes/entry-state/README.md). Each run shows, with the serial marker:

1. the core's mode at entry (EL2 or HS-mode, or EL1 or S-mode for A);
2. a guest runs in its mode and calls the core (`hvc` or `ecall`/`svc`);
3. the guest reads or writes memory the core did not map for it and the core takes the fault (second-stage fault for B, page fault for A);
4. a guest that loops forever is preempted by a timer interrupt the core receives.

Runs: aarch64 under TCG and, if it works, HVF; riscv64 under TCG with `-cpu` enabling the H extension (`h=true`), booted with the default OpenSBI (`-bios default`), so the core enters in S-mode (HS-mode under H) and reaches its timer through SBI or Sstc; the `-bios none` M-mode path is #4's. *(main session's call)* Under HVF the spike arms the physical timer, not the virtual one, because the EL2 virtual timer interrupt is lost under HVF nested virtualization ([dev-environment](../../research/dev-environment.md#hvf-nested-virtualisation-el2)); the loss is a finding, not a workaround to hide. HVF nested virtualization is nVHE only as of macOS 26.3 and a VHE run (option C) is TCG-only or not run: C is assessed in the note, and the spike runs it only if cheap. Each outcome is logged with the command and output, including a run that cannot start (for example HVF refusing EL2): that is a finding. Run flags stay within the runner's allowlist ([xtask/src/spike/metadata.rs](../../../xtask/src/spike/metadata.rs)); a flag or machine key it lacks is a change in its own chunk and is recorded as a limit. The spike keeps its code small (a size over about 500 lines of Rust and assembly is a reason to cut a run, not to continue). *(main session's call)* Cut in this order, last first kept: B on aarch64, A on aarch64, B on riscv64, A on riscv64; within a run, check 4 (preemption) goes before checks 1 to 3, and each cut is logged and states what it does not set up ([lesson spikes-2](../../lessons/spikes.md)). It stays in the repository after the chunk, so the runs can be repeated.

### 4.4 Decision criteria

*(main session's call)* In this order: (1) whether the option rules out a role-2 goal or a scenario of ADR 0003, and what is given up; (2) whether M4's five demonstrations (ADR 0003) can be tested automatically on all three architectures under QEMU with it, where an option that cannot be tested on an architecture (x86_64 B: TCG has no `vmx`, and SVM guests under TCG are unverified) is marked provisional there, with the chunk that should test it, and does not by itself rule the option out; (3) what the core must trust and save; (4) simplicity, since role 1 is learning and the maintainer must be able to explain the code. The decision may differ per architecture only if the note states what the shared core can assume across them.

### 4.5 ADR 0004

Records the decision, the options given up and why, and what the decision means for ADR 0003's scenarios. If an option rules out a role-2 goal or a scenario, the ADR says what is lost ([ADR 0003](../../adr/0003-goals-and-minimum-hardware.md), "How later work uses this ADR"). ADR 0003 makes virtualization features (VMX with EPT, SVM with nested paging, EL2 with stage 2, the H extension) optional on every architecture and says that making an optional feature required supersedes it. *Decided by the maintainer (2026-12-06):* ADR 0004 does not amend ADR 0003 on its own. If the evidence points to an option that needs those features required, the chunk stops before writing the ADR and asks the maintainer, who decides whether ADR 0004 amends ADR 0003's minimum-CPU table in this pull request, whether the choice falls back to A, or whether a separate chunk supersedes ADR 0003.

## 5. Requirements

- **009-R1** The note MUST cover options A and B for each of x86_64, aarch64 and riscv64, and each claim MUST cite a source or a logged command, or be marked unverified or reasoning.
- **009-R2** The note MUST say for each option what a guest kernel can do without the core and what it must ask the core for.
- **009-R3** The note MUST answer or defer, with a reason and a named chunk, each item that ADR 0003 and open-questions.md assign to #3.
- **009-R4** The note MUST assess each option against S1 to S4 and role 2.
- **009-R5** The spike MUST run, for each of aarch64 and riscv64, options A and B through §4.3's four checks, or log why a check cannot run.
- **009-R6** Every "measured here" claim MUST point to a `log.md` entry with the command and output.
- **009-R7** ADR 0004 MUST be `Accepted` in the same pull request (the maintainer's approval of the spec is its approval, [stage 2](../../../.claude/skills/chunk/stages/2-grill.md)), `docs/adr/README.md` MUST list it, and `open-questions.md` row 1 and the M1 rows of the assignments table MUST say what it settled. The roadmap changes only if an M-goal changes.
- **009-R9** The spike's `README.md` MUST say what each run showed and what it does not set up, and each run's command and output MUST be in `log.md`.
- **009-R8** The spike MUST follow [spikes/README](../../../spikes/README.md) (own directory with a README, `cargo xtask spike check` passes, no code copied from other projects).

## 6. Cross-cutting concerns

- **`unsafe`:** spike code only: inline assembly and system-register access in the spike's entry and trap code, as [ADR 0002](../../adr/0002-unsafe-policy-undecided.md) allows. The ADR sets no `unsafe` policy.
- **Privilege and trust boundaries:** the subject of the chunk. ADR 0003's trusted roles A to D (boot code, resident firmware, firmware services, code below the instruction set) hold under both options and the note says where each option changes what the core can intercept.
- **Architecture portability:** the note's main output: the per-architecture differences, and what the shared core can assume under the chosen option.
- **Concurrency and memory ordering:** n/a for the spike (one core); the note says what each option implies for multicore state saving.
- **Interfaces and ABI:** none frozen. The ADR constrains #6's call ABI (hypercall instruction or system call per option).
- **Goals and scenarios (ADR 0003):** each option is assessed against S1 to S4 (§4.2, Fit); the chunk's own ADR follows the "rules out" rule.
- **Hardware and specification assumptions:** manuals in `reference/text/`, cited by id, version and section ([reference/README](../../../reference/README.md#citing-a-specification)); QEMU at the version `cargo xtask doctor` reports.
- **Testing level:** QEMU only, TCG and HVF on the M4 Pro; no CI change (the spike is built, not run, by `cargo xtask ci`). No x86_64 virtualization run, and no real hardware.
- **Performance:** none measured; the note may give cited costs of exits and mode switches from prior work, labelled as other systems' numbers.
- **Documentation:** the note, the ADR, the spike README, updates to the three indexes.
- **Policy changes:** none.

## 7. Alternatives considered

- **Note only, ADR later.** Rejected by the maintainer: the spike is wanted so the ADR rests on running code.
- **Spike on all three architectures with PVH boot for x86_64.** Rejected: changes a CI-enforced tool, pre-empts #4's boot path, and TCG cannot run VMX guests.
- **aarch64 only.** Rejected: the maintainer chose both architectures the runner supports.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 009-R1 to R4 | Review (`review-sources`, `review-spec`) of the note against the cited sources |
| 009-R5 | `cargo xtask spike run privilege-model` output, logged |
| 009-R6 | `review-docs` and lesson docs-3 check |
| 009-R7 | ADR and index diffs; `cargo xtask check-docs` |
| 009-R8 | `cargo xtask spike check`, `cargo xtask ci` |

## 9. Done when

- [x] Note, spike, ADR 0004 and index updates are in the chunk's pull request (#73), merged on the go-ahead.
- [x] `cargo xtask ci` passes (exit 0 on the last code commit; CI on the pull request is pending).
- [x] #6 and #7 can start from the ADR without reopening the privilege question (ADR 0004 decision 5 gives each its constraints).

## 10. Open questions

None. The one the grill raised, whether this chunk may require virtualization features, is decided in §4.5 (the chunk stops and asks at that point).

*(main session's call)* Plan step 1 extracts the text of `arm-arm` and `amd-apm`: their PDFs are in `reference/files/` but `reference/text/` has no `arm-arm.txt` or `amd-apm.txt`, so `cargo xtask refs` is run for them, outside the sandbox if it needs it and with a memory bound (the Arm manual is 129 MB).

## 11. Prior art and sources

Starting points, to be verified: architecture-landscape.md's notes on Dune, Xen and the exokernel papers; goals-and-hardware §2. Never code copied from other projects (ADR 0001).
