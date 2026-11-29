# M1.7 log: what the exokernel is for, and the hardware it assumes

- **Status:** Living (2026-11-29)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-11-29 done branch m1.7-goals-hardware-baseline created and pushed; brainstorm started.
- 2026-11-29 decision outputs: research note in docs/research/, ADR 0003, open-questions.md assignments, seed-note corrections, README indexes; the chunk folder holds only spec, plan and log.
- 2026-11-29 decision (maintainer, Q1-Q2) goal roles: optimize now for experiments (exokernel, library OSes, other kernels, shim) and learning; must not rule out production use, hostile guests, real multicore performance, future hardware. Tie-break: experimentation wins, but closes off none of those without an ADR saying what is given up and why.
- 2026-11-29 decision (Q2) depth goes to decisions that are expensive to reverse; hardware labelled available / specified, not widely available / speculative, with the minimum CPU from available only; a short list of speculative candidate experiments (idea, prior work, needs from the core, cheap test); no "new" claim without a prior-work search; no prototypes.
- 2026-11-29 decision add to the expensive-to-reverse list: accounting of kernel memory and CPU time, device sharing, boot-time authority, failure and restart. Shorter entries: measuring experiments (each candidate says what result would count against it), limits of what QEMU shows, trusted firmware below the core, room to verify, and a goal that the maintainer can explain how the code works (maintainer agreed).
- 2026-11-29 decision (maintainer, Q3) real hardware: design for real machines, run only on QEMU for now; the minimum CPU is stated in terms of buyable processors; no board or date committed; what QEMU cannot show is marked unverified; the note names candidate first boards. Assumption: no target hardware owned (not stated).
- 2026-11-29 decision (maintainer, Q4) modern by default: require a recent feature when it simplifies or hardens the core or protects a kept-open option, only if it works in a QEMU setup we can run (M4 Pro or CI) and is in buyable processors on each architecture requiring it; otherwise optional or noted. RISC-V follows the same rule; the shared design depends on no feature unless each architecture has it or a stated alternative.
- 2026-11-29 decision (maintainer, Q5) M4 must show on one CPU core: two meaningfully different designs; hardware blocks each from the other's memory except what is explicitly shared; the core preempts a looping guest; a typed message sent using only granted permissions; one guest's crash leaves the other running; tested automatically on all three architectures under QEMU. Multicore, forced reclaim and shared devices are designed for, not demonstrated. The two guest designs are chosen in M4.
- 2026-11-29 decision (maintainer, Q6) the project will not attempt, until a later ADR says otherwise: 32-bit; existing-software compatibility in the core (a guest or layer may provide it); stable interfaces; a daily-use desktop; a formal verification or certification commitment (verification is not ruled out); defence against physical attacks. Confidential computing, full VMs and GPUs/accelerators stay open options.
- 2026-11-29 decision (maintainer, Q7) one note with a bounded scope (prior work only where it informs an expensive decision; hardware only where it affects one or the minimum CPU; about five experiments), no prototypes; the main session proposes experiment ideas after the research and discusses them before that section is written, one extra stop in the work stage for this chunk.
- 2026-11-29 decision (my call) assignment rule for open questions that fit no M1 chunk, and a roadmap M4 link to ADR 0003 (spec §4.5).
- 2026-11-29 done draft spec written.
