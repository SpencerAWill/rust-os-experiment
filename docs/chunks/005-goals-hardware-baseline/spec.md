# M1.7: What is the exokernel for, and what 2026 hardware does it assume?

- **Status:** Implemented (PR #42, 2026-12-04)
- **Kind:** research · **Milestone:** M1 (research and architecture decisions) · **Depends on:** none · **Decides:** ADR 0003 (goals and minimum hardware)
- **Issue:** #25
- **Estimated size:** about 900 changed lines of documents (an estimate, not a limit)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

The question: what is the exokernel for, which decisions would be expensive to reverse, and what hardware may the design assume on x86_64, aarch64 and riscv64? M1.1 and M1.4 need these answers, and the seed notes that touch them are unverified model output. The chunk produces a cited research note, ADR 0003 (§4.3) and an updated list of open questions; it writes no code.

## 2. Goals and non-goals

**Goals:** a goals and trust statement later chunks can test a design against; prior work from primary sources; a minimum CPU per architecture; every known open design question assigned.

**Non-goals:** the privilege model (M1.1), the exokernel interface (M1.4), the shim's placement and first feature (M1.5), the testing and `unsafe` policy (M1.3), choosing the two M4 guest designs (M4), prototypes and spikes.

## 4. Reference-level design

### 4.1 Decided with the maintainer

The note builds on these and ADR 0003 records them. Research that contradicts one is an escalation, not a rewrite.

**Goal roles.**

1. **Optimized for now:** experimenting with the exokernel, library OSes, other kernels and the shim; learning. The maintainer can explain how the code works.
2. **Not to be ruled out:** production use, hostile guests, performance on real multicore hardware, where hardware is heading.
3. **Tie-break:** experimentation wins, but closes off nothing in role 2 without an ADR saying what is given up and why.

**Reference scenarios.** Imagined uses that test a design. They are not features the project commits to build. They pull against each other on purpose, and the note says where.

- **S1, kernel lab:** two very different guest kernels run side by side; one keeps crashing or misbehaving without affecting the other.
- **S2, record and replay:** one guest's run is recorded and replayed with the same behaviour, to track down a bug.
- **S3, fast server:** one guest drives a network card with as little core involvement as possible, on several CPU cores.
- **S4, untrusted tenants:** guests actively hostile to each other share a machine, including one of its devices.

**Real hardware.** The design targets real machines and runs only on QEMU for now. No board or date is committed, and no target hardware is assumed to be owned. What QEMU cannot show is marked unverified.

**Minimum CPU rule.** A recent feature is required when it makes the core simpler or safer, or keeps a role-2 option open, and only if (a) it works in a QEMU setup this project can run, on the M4 Pro or in CI, and (b) processors that can be bought have it, from at least two independent vendors outside server hardware (any other kind of machine counts: desktop, laptop, development board or other), on each architecture that requires it. For x86_64 that means Intel and AMD. A server-only or single-vendor feature stays optional, and the note records why it matters. Otherwise it is optional or noted for later. Legacy mechanisms not needed are skipped. RISC-V follows the same rule; the shared design depends on no feature unless each architecture has it or a stated alternative.

**What M4 must show,** on one CPU core, tested automatically on all three architectures under QEMU:

- two meaningfully different guest designs run at once;
- the hardware blocks each from reading or writing the other's memory, except what is explicitly shared;
- the core takes the CPU back from a guest that loops forever;
- they exchange a typed message using only permissions they were given;
- one guest's crash leaves the other running.

Multicore, forced revocation of memory and shared devices are designed for, not demonstrated. This chooses no CPU mode (M1.1) and does not stop a guest from isolating its own programs with the compiler.

**Not attempted,** until a later ADR says otherwise: 32-bit; compatibility with existing software in the core (a guest or a layer above may provide it); stable interfaces; a daily-use desktop; a commitment to formal verification or security certification (the design tries not to rule verification out); defence against physical attacks. Confidential computing, full virtual machines and GPUs or accelerators stay open options.

### 4.2 The research note: `docs/research/goals-and-hardware.md`

| Part | Sub-questions | Read first | Evidence that settles it |
|---|---|---|---|
| Goals and trust | What each goal role asks of a design. What is trusted, including firmware and boot code below the core, some of which may stay active with more privilege. What M4 demonstrates | §4.1; the seed notes; firmware specifications in `reference/` | §4.1, plus a cited source for each claim about what runs below the core, per architecture |
| Prior work | For each design: what to borrow, what has aged, which entry of the expensive list it informs | Primary papers and project documents. Starting list: the MIT exokernel papers, seL4, Barrelfish, Dune, Arrakis, IX, Nemesis, Xen, Theseus, CHERI | A cited primary source. A system may be added or dropped with the reason in the note; only designs that inform a listed entry stay |
| Hardware | Which features change a listed entry or the minimum CPU, per architecture; the minimum CPU; what can be tested on the M4 Pro or in CI; what QEMU does not show (caches, timing, multicore ordering, device behaviour); candidate first boards, uncommitted | [`dev-environment.md`](../../research/dev-environment.md), `reference/manifest.toml`, vendor and standards pages | The hardware rules below |
| Expensive-to-reverse decisions | For each: the options, what is costly to add later, which chunk decides it; for each option, whether it supports, hinders or rules out each of S1 to S4 (or does not affect it) | The prior work and hardware parts | Cited costs where a source exists; otherwise reasoning labelled as reasoning |
| Room to experiment | About five candidate experiments | §4.4 | Per experiment: the idea, prior work found, what it needs from the core, a cheap test, and the result that would count against it |
| Measuring and verifying | What comparing two designs needs (tracing, repeatable runs); what keeps the core small and host-testable enough to leave verification possible (the policy is M1.3's) | The prior work | Cited sources or labelled reasoning; short entries |

*(main session's call)* Depth is bounded by the evidence column and the "informs a listed entry or the minimum CPU" test, not by a line count.

**The expensive-to-reverse list** is at least: multicore structure; DMA and the IOMMU; revocation, including from an uncooperative guest; calls, events and interrupt delivery; leakage and interference through shared caches, timers and scheduling; assumptions that cores and memory are alike, and room for newer protection features; accounting of kernel memory and CPU time; device sharing; who holds authority at boot; failure and restart of a guest or a core; interposition.

**Interposition** asks what the shim must be able to observe, control or block, per architecture and at what cost. It covers each source of a guest's nondeterminism that S2 would have to capture or control (at least interrupts, time reads, hardware random numbers, device writes to memory and interaction between cores), what fault injection and a permission firewall need, and whether the cost can be limited to guests that enable it. The note states the result as questions M1.4 must answer. Where the shim sits and which feature comes first stay M1.5's, and no guest is required to be replayable.

**Hardware rules.**

- *(main session's call)* "Hardware" and "minimum CPU" cover the CPU and the platform parts a listed entry depends on: IOMMU, interrupt controller and timers, under the same rules. How hardware is described (ACPI or devicetree), the firmware and the boot loader are M1.2's.
- *(main session's call)* The minimum holds what is required whichever way M1.1 decides. Virtualization features (VMX/SVM, EL2, the H extension, nested paging) are assessed and labelled like the rest, with what each M1.1 option would have to require, and are not required here.
- Each feature is labelled **available** (processors that can be bought have it, with a named processor or product and a source), **specified** (published or ratified, not widely available) or **speculative** (announced, proposed or research).
- Where "widely" is a judgement, the note gives the reason. A claim that cannot be sourced is marked unverified and cannot support a required feature.
- The minimum CPU is built from available features only, by §4.1's rule. For each required feature the note says what it does for the design, what excluding older processors costs, and how condition (a) was checked: a command run on the M4 Pro (output in `log.md`), a CI run, or QEMU's documentation or source at a named version. A check by documentation alone is labelled so, with the chunk that should run it. *(main session's call)* A CI run means one the existing workflows already make; none is added. A required feature checked by documentation alone is marked provisional in the note and ADR 0003.
- Read-only queries, such as asking QEMU which CPU features it reports, are allowed. A claim that only running our own code would settle is marked unverified, with the chunk that should test it.
- Candidate first boards are stated as of the note's date.

### 4.3 ADR 0003

`docs/adr/0003-goals-and-minimum-hardware.md` records §4.1, the reference scenarios included as tests rather than commitments, and, from the note, the minimum CPU per architecture (required features, and optional ones worth naming) and the trusted components. *(main session's call)* Trusted components are stated as roles that hold whatever the boot path is (for example, firmware that stays resident with more privilege than the core); the note may name examples, and M1.2 chooses the stack. It also states how later work uses it: a design that **rules out** a role-2 goal or a reference scenario needs a new ADR saying what is given up and why; one that **hinders** it states the reason in its spec. It cites the note. It decides nothing in §2's non-goals; where the evidence leans one way on M1.1 or M1.4, the note says so and the ADR does not.

*(main session's call)* The check this adds to later chunks (§4.6) also covers a chunk's own ADR.

### 4.4 Candidate experiments: one more conversation

After the other parts are written, the main session proposes experiment ideas and **waits** for the maintainer to discuss them, adding their own, before the section is written. This is a stop in the work stage beyond the loop's three, for this chunk only. *(main session's call)* In the same conversation the main session presents the proposed minimum CPU and trusted components, so the maintainer sees them before ADR 0003 is written; the ADR is written `Accepted`, and the merge go-ahead covers its final text. No idea is called new unless a search for prior work found none, and then the note says what was searched. Experiments are labelled speculative and commit the project to nothing.

### 4.5 Other documents

- [`open-questions.md`](../../research/open-questions.md): every entry of the expensive-to-reverse list, and every other open design question the note finds, has a row naming who answers it. My call: a question that M2, M3 or M4 depends on goes to an M1 chunk (widening its row's scope, without editing its issue) or, if none fits, to a proposed new M1 chunk: its row says "proposed", work does not stop, and the chunk opens a follow-up issue for it at close-out, which the maintainer schedules or reassigns; any other names the later milestone, since later chunk IDs do not exist yet.
- Seed notes: a claim this chunk checks is replaced by the cited version or marked wrong under Corrections. Claims it does not check are left.
- `docs/research/README.md` and `docs/adr/README.md`: index entries.
- My call: [`roadmap.md`](../../roadmap.md)'s M4 exit criteria link to ADR 0003's M4 demonstration, and its status line records the amendment.
- `reference/manifest.toml` changes only if a cited specification needs adding; #18 (PVH, Multiboot2) stays separate.

### 4.6 Checking later designs against ADR 0003

- [`_template/spec.md`](../_template/spec.md) §6 gains the line **Goals and scenarios (ADR 0003)**: does this design hinder or rule out a role-2 goal or any of S1 to S4? If so, what is lost, and which ADR records it. "No effect" is answered with a reason.
- The spec conformance review item in [CONTRIBUTING.md](../../../CONTRIBUTING.md#reviews-before-a-pull-request) gains: check that line's answer against the design and ADR 0003.
- No CI check: a script cannot judge the answer. Specs accepted before this chunk are not edited.

### 4.7 Walkthrough at the merge stop

Supports goal role 1's "the maintainer can explain how the code works". A pull request that changes code has a **Walkthrough** section: the path through the code, the rules the design relies on, anything surprising and where to start reading. At the merge stop the main session points to it and answers questions. It is for understanding, not a quiz: it asks the maintainer nothing, they may skip it, and they may write or change any code themselves. It adds no stop.

- It is stated in [`workflow.md`](../../workflow.md), [stage 7](../../../.claude/skills/chunk/stages/7-close-out.md) of the chunk skill and the [pull request template](../../../.github/PULL_REQUEST_TEMPLATE.md).
- *(main session's call)* "Changes code" means any Rust source in the diff, spikes included; chores too. Otherwise the section says "None". It is updated if the code changes before the merge. It applies from this chunk's merge on.

## 5. Requirements

- **M1.7-R1** The note MUST open with a status and provenance line, and every factual claim MUST cite a source or be marked unverified. A claim from the seed transcript MUST NOT be kept without an independent source.
- **M1.7-R2** The note's goals and trust part MUST state §4.1's goals, reference scenarios, M4 demonstration and exclusions, and what is trusted on each architecture.
- **M1.7-R3** Each system in the prior-work part MUST have a primary source, what to borrow, what has aged and the listed entry it informs. A system dropped from the starting list MUST have a reason.
- **M1.7-R4** The hardware part MUST follow §4.2's hardware rules on all three architectures and state each minimum CPU.
- **M1.7-R5** Every entry of the expensive-to-reverse list MUST have its options, what is costly to add later, who decides it, and each option's effect on S1 to S4 (§4.2) with the reason; the note MUST say where the scenarios conflict.
- **M1.7-R6** The experiments section MUST be written after the §4.4 conversation, with the five fields per experiment and no unsupported claim of novelty.
- **M1.7-R7** ADR 0003 MUST contain what §4.3 lists, follow from the note, and decide none of the non-goals.
- **M1.7-R8** The documents in §4.5 MUST be updated as it says, and every open question MUST be assigned.
- **M1.7-R9** The note MUST contain §4.2's "Measuring and verifying" entries.
- **M1.7-R10** The interposition entry MUST cover what §4.2 lists on all three architectures, and `open-questions.md` MUST assign its questions to M1.4.
- **M1.7-R11** The spec template and the spec conformance review item MUST change as §4.6 says, and ADR 0003 MUST state §4.3's rule for later work.
- **M1.7-R12** The walkthrough MUST be added to the three files §4.7 names, with no new stop.

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, because no code is written.
- **Privilege and trust boundaries:** studied (what is trusted, §4.2); which CPU modes is M1.1's.
- **Architecture portability:** the minimum CPU rule and the per-architecture hardware part (§4.1, §4.2).
- **Concurrency and memory ordering:** studied as the multicore and DMA entries; nothing is designed.
- **Interfaces and ABI:** n/a, because M1.4 decides them; none is stable (§4.1).
- **Hardware and specification assumptions:** the subject of §4.2; specifications are cited as in [reference/README.md](../../../reference/README.md#citing-a-specification).
- **Testing level:** documents only; read-only host and QEMU queries.
- **Performance:** no measurements; a performance figure needs a source that says what was measured and on what.
- **Documentation:** §4.2 to §4.5.
- **Policy changes:** ADR 0003; §4.6's change to the spec template and the spec conformance review; §4.7's walkthrough. No CI change; the loop's stages and waits are unchanged.

## 7. Alternatives considered

- **Several notes** (prior work, hardware, design questions): each is easier to read, but each decision draws on all three, so links and repetition grow.
- **Prototypes in QEMU:** stronger evidence, but a larger chunk, and awkward while the `unsafe` policy is undecided.
- **One goal alone** (isolation, learning or performance): rejected for the goal roles of §4.1.
- **Choosing a board now, or treating QEMU as the target:** the first lets one board's limits shape the design; the second works against production use.
- **A broad-compatibility or newest-only minimum CPU:** the first carries paths nobody here would test; the second contradicts designing for real machines.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R3 | `review-sources` checks claims against their sources |
| R2, R4, R5, R6, R9, R10 | `review-spec` finds each item in the note; `review-sources` checks the hardware labels, the QEMU checks (against `log.md`) and the novelty claims; for R6, `log.md` records the conversation before the section's commit |
| R7 | `review-spec` against §4.3; `review-sources` checks the ADR follows from the note |
| R8 | `review-spec` and `review-docs` compare the note's open questions with `open-questions.md` and check §4.5's files |
| R11 | `review-spec` reads the template, CONTRIBUTING.md and the ADR against §4.6 and §4.3 |
| R12 | `review-spec` and `review-docs` read the three files against §4.7 |
| All | `cargo xtask ci` |

## 9. Done when

- [x] The note and ADR 0003 meet R1 to R7, R9 and R10. (review-spec rounds 1 and 2: R1 to R12 met; review-sources rounds 1 to 3, findings fixed; `log.md`)
- [x] §4.5's documents are updated (R8) and §4.6's check and §4.7's walkthrough are in place (R11, R12). (step 12 pairing table and steps 13 and 14 in `log.md`; review-spec)
- [x] `cargo xtask ci` passes, and `review-spec`, `review-docs` and `review-sources` have no open blocker or should-fix. (ci exit 0 at 166940c; every finding fixed, `log.md`; CI on PR #42 pending)

## 10. Open questions

None.

## 11. Prior art and sources

The reading list is §4.2's; sources are cited in the note.
