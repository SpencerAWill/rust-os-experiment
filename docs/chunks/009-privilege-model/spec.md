# 009: Where do the exokernel and the microkernels run?

- **Status:** Draft (2026-12-06)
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

### 4.2 The research note: `docs/research/privilege-model.md`

| Part | Sub-questions | Read first | Evidence that settles it |
|---|---|---|---|
| Per architecture, per option | What each mode lets a guest kernel do itself (own page tables, interrupts, privileged instructions) and what must go through the core. What state the core saves. Which firmware calls the core can intercept (*authority at boot*). Whether second-stage translation, virtualization-delivered interrupts and virtualization exits exist (the three entries of [goals-and-hardware](../../research/goals-and-hardware.md) §4 that name #3) | goals-and-hardware §3.2 to §3.5 and §4; `reference/text/` manuals (Intel SDM, AMD APM, Arm ARM, RISC-V privileged) | A cited manual section per claim; QEMU facts from the spike or a command logged |
| What QEMU on the M4 Pro runs | For each architecture and option: TCG, HVF, nested virtualization (does HVF give a guest EL2 here?), what is unverified | [dev-environment](../../research/dev-environment.md), the spike | The spike's logged runs; a read-only query or manual for what cannot be run |
| Prior work | How seL4, Xen, Dune, Arrakis, IX, Nova or similar placed their core and what it cost | goals-and-hardware §2 first, then primary sources | A cited primary source |
| Fit | Each option against S1 to S4 and role 2 (ADR 0003): helps, hinders, rules out or neutral, with the reason; what each option makes impossible to add later | the parts above | Cited, or labelled reasoning |

### 4.3 The spike: `spikes/privilege-model/`

*(main session's call)* One binary per option's core and a minimal guest, for aarch64 and riscv64, started from [`spikes/entry-state/`](../../../spikes/entry-state/README.md). Each run shows, with the serial marker:

1. the core's mode at entry (EL2 or HS-mode, or EL1 or S-mode for A);
2. a guest runs in its mode and calls the core (`hvc` or `ecall`/`svc`);
3. the guest reads or writes memory the core did not map for it and the core takes the fault (second-stage fault for B, page fault for A);
4. a guest that loops forever is preempted by a timer interrupt the core receives.

Runs: aarch64 under TCG and, if it works, HVF; riscv64 under TCG. Each outcome is logged with the command and output, including a run that cannot start (for example HVF refusing EL2): that is a finding. Run flags stay within the runner's allowlist ([xtask/src/spike/metadata.rs](../../../xtask/src/spike/metadata.rs)); a flag or machine key it lacks is a change in its own chunk and is recorded as a limit. The spike keeps its code small (a size over about 500 lines of Rust and assembly is a reason to cut a run, not to continue) and states what it does not set up ([lesson spikes-2](../../lessons/spikes.md)). It stays in the repository after the chunk, so the runs can be repeated.

### 4.4 ADR 0004

Records the decision, the options given up and why, and what the decision means for ADR 0003's scenarios. If an option rules out a role-2 goal or a scenario, the ADR says what is lost ([ADR 0003](../../adr/0003-goals-and-minimum-hardware.md), "How later work uses this ADR"). It states which required or optional features of ADR 0003's minimum-CPU table the choice changes; a change to that table is a superseding ADR, an escalation.

## 5. Requirements

- **009-R1** The note MUST cover options A and B for each of x86_64, aarch64 and riscv64, and each claim MUST cite a source or a logged command, or be marked unverified or reasoning.
- **009-R2** The note MUST say for each option what a guest kernel can do without the core and what it must ask the core for.
- **009-R3** The note MUST answer or defer, with a reason and a named chunk, each item that ADR 0003 and open-questions.md assign to #3.
- **009-R4** The note MUST assess each option against S1 to S4 and role 2.
- **009-R5** The spike MUST run, for each of aarch64 and riscv64, options A and B through §4.3's four checks, or log why a check cannot run.
- **009-R6** Every "measured here" claim MUST point to a `log.md` entry with the command and output.
- **009-R7** ADR 0004 MUST be accepted with the spec's approval of the pull request, and `docs/adr/README.md`, `open-questions.md` and the roadmap MUST be updated.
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

- [ ] Note, spike, ADR 0004 and index updates are merged by the chunk's pull request.
- [ ] `cargo xtask ci` passes.
- [ ] #6 and #7 can start from the ADR without reopening the privilege question.

## 10. Open questions

None before the grill.

## 11. Prior art and sources

Starting points, to be verified: architecture-landscape.md's notes on Dune, Xen and the exokernel papers; goals-and-hardware §2. Never code copied from other projects (ADR 0001).
