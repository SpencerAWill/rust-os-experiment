# 014: What is the exokernel interface?

- **Status:** Implemented (PR #92, 2026-12-07)
- **Kind:** research · **Milestone:** M1 (research and architecture decisions) · **Depends on:** none (judged against [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md); constrained by [ADR 0004](../../adr/0004-privilege-model.md), [ADR 0005](../../adr/0005-boot-path-and-toolchain.md) and [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md)) · **Decides:** ADR 0007 (exokernel interface)
- **Issue:** #6, the chunk issue (the pull request closes it)
- **Estimated size:** about 1,300 changed lines of documents and about 600 lines of spike code and 400 of its tests (estimates; §4.5 sets the cut point)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

The question: what does a guest see of the core? Which resources the core multiplexes and how each is named, how authority is represented, handed out, accounted and taken back, and how calls, events and faults cross between a domain and the core on x86_64, aarch64 and riscv64. M3 (frame allocator, page tables, capability table, domain creation, revocation; [roadmap](../../roadmap.md)) builds against the answer, M4 shows ADR 0003's five demonstrations through it, and the shim ([#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7)) works on its events. The chunk produces a cited research note, a host-tested model of the capability bookkeeping (a spike) and ADR 0007.

## 2. Goals and non-goals

**Goals:**

- the interface decided for everything M3 and M4 build against (§4.3);
- every item assigned to #6 answered, or shaped and deferred to a named chunk (§4.4);
- the interface tested end to end against the whole system the project was started for: the core, the shim at its trap boundary, microkernel and library-OS guests, their own applications, the initial domain, and later compatibility domains (§4.2, part L) (*decided by the maintainer, 2026-12-06*);
- running evidence for the bookkeeping that is costliest to change later: derivation, bounded restartable revocation, caller-supplied kernel memory, fault routing (§4.5);
- names a reader can understand without the transcript (§4.2, part A).

**Non-goals:**

- kernel code: the spike is never built on ([spikes/README](../../../spikes/README.md#rules)); M3 writes the core from ADR 0007;
- exact call numbers, error-code values and Rust types: M3's first chunk (*decided by the maintainer, 2026-12-06*; §4.6);
- where the shim sits and its first feature (#7); the crate layout and the seam between logic and hardware ([#8](https://github.com/SpencerAWill/rust-os-experiment/issues/8)); whether kernel crates may depend on external crates (left open by ADR 0006);
- the full mechanism for device sharing, DMA, leakage and the interposition features: the note fixes only what is costly to add later and names the chunk that decides the rest (*decided by the maintainer, 2026-12-06*);
- a QEMU spike of the call ABI or of event delivery (*decided by the maintainer, 2026-12-06*): the [privilege-model spike](../../../spikes/privilege-model/README.md) already ran a guest call, a fault and preemption on aarch64 and riscv64; the convention is settled from the manuals;
- performance measured on hardware; any change under `xtask/`.

## 3. Guide-level explanation

A builder of M3's capability-table chunk opens ADR 0007 and finds: the objects the core knows (domains and what holds their address spaces and execution contexts, capabilities, frames, kernel memory, cores and time, interrupts), the operations, including mapping and unmapping frames, on each with their errors, which registers carry a call on each architecture, the layout of an event, and what happens when a domain faults. The research note behind it says, for each choice, the options weighed (including the three hypotheses of §4.2 and what the evidence said of each), the sources, the spike runs, and which scenario each option helps or hinders. A reader who knows only the original conversation finds its names (`ExoCall`, `ExoSharedPage`, `CapId`, "Domain 0" and the rest) mapped once to the ones used here.

## 4. Reference-level design

### 4.1 Inherited constraints

The note does not reopen these; it cites them.

- **ADR 0003:** goal roles 1 to 3, scenarios S1 to S4, trusted roles A to D; the design MUST NOT assume an IOMMU or interrupts that cannot be forged; multicore, forced revocation and shared devices are designed for, not demonstrated; a design that rules out a role-2 goal or a scenario needs an ADR.
- **ADR 0004:** the core in kernel mode, guests in user mode on all three architectures; a guest enters the core by system call; faults and interrupts reach a guest only as upcalls or events, defined from the first version; call numbers and the register convention are independent of the entry instruction, so a later virtualization-mode guest kind can share the ABI; direct interrupt delivery, hardware guest-physical translation and virtualization exits are not available.
- **ADR 0005:** the boot-information structure the core consumes; on riscv64 the timer and inter-processor interrupts go through SBI.
- **ADR 0006:** the architecture-independent logic of the core is host-tested; `unsafe` only in confined modules.
- **ADR 0001:** the original conversation ([`docs/research/sources/gemini-architecture-conversation.txt`](../../research/sources/gemini-architecture-conversation.txt)) is an idea source; its interface sketch (lines 476 to 596) is not reused as code, and its claims are checked like any other source.

### 4.2 The research note: `docs/research/exokernel-interface/` (one file per part)

**Three hypotheses the evidence decides** (*decided by the maintainer in the grill, 2026-12-06*: the brainstorm's domain tree and strict stance, and the grill's domain shape, become the note's starting hypotheses, not decisions; log). Each is compared with its alternatives on the measures named, weighed together where they interact (H1 and H3 do), and ADR 0007 takes the option the evidence supports by §4.7's criteria. Each measure is cited, counted from the design and labelled so, or measured here (014-R9).

| Hypothesis | Alternatives weighed | Measures |
|---|---|---|
| **H1. Domain tree** (part D): a domain creates child domains from a subset of its capabilities through the same interface; each domain names a handler for its faults and for calls the core does not recognise, its parent by default; M4 needs one level, deeper nesting is designed for | a flat structure, one domain per guest; handlers named freely with no hierarchy (seL4 fault endpoints); a recursive virtual-machine interface (Fluke) | core crossings per call from a guest's application to its guest kernel and per fault, and what reduces them (Fluke, L4Linux figures with their machine and date); whether part L's five steps can be expressed; core object types and operations added; what destroying or revoking a subtree costs |
| **H2. Strict stance** (parts G, H): the core multiplexes, protects and notifies; what a guest can build safely from granted resources stays out of the core, including messages over shared frames with a notify event and scheduling within a time slice | a small message call in the core (seL4, L4); core-scheduled threads (H3's second alternative) | for each candidate core abstraction, whether guests can provide it safely, with the source; core crossings per M4 message round trip in each option; latency relevant to S3; core object types and operations, and what each adds to verification (goals-and-hardware §5) |
| **H3. Domain shape** (part B): a domain is one address space with one execution context on each core it is granted; its threads are its own, scheduled within its slice using events; isolation for a guest's applications comes only through child domains | address-space and thread objects held by capability (seL4's VSpace and TCB); one address space with a per-core dispatcher object the domain's threads run on (Barrelfish) | whether part L's guests (a microkernel guest, M4's two guests, a POSIX-style compatibility domain) can each be expressed; core crossings for an application's call to its guest kernel, a switch between two threads of one guest, and a thread blocking on a call; core object types and operations; whether per-core state stays local (part I); whether guest-scheduled threads worked where tried (scheduler activations, Barrelfish, Xok/ExOS) |

Mapping and unmapping frames in a domain's address space, the rights a mapping needs and the batched form of those calls are in scope whichever H3 option holds (ADR 0004 leaves batching to #6).

**Stops.** The chunk stops and asks the maintainer when every option of a hypothesis would rule out a role-2 goal, a scenario of ADR 0003 or one of M4's five demonstrations, or when the option the evidence supports would change one of the maintainer's fixed decisions (scope, names, ABI detail, the spike's shape) or amend ADRs 0003 to 0006. Otherwise the note's verdict on each hypothesis stands, is logged when reached, and is reported to the maintainer at the review pause. *(main session's call)*

| Part | Sub-questions | Read first | Evidence that settles it |
|---|---|---|---|
| A. Names | The objects of the interface and a glossary of readable names (*decided by the maintainer, 2026-12-06*: names of this project's own, not the transcript's); each transcript name mapped once to its replacement; terms already used in the ADRs (guest, domain, core) kept consistent | the transcript, lines 476 to 596; ADRs 0003 to 0006 | The glossary itself; each mapping cites the transcript line |
| B. Resources and their names | Which resources the core multiplexes: frames, kernel memory, cores and time, interrupts, device registers (MMIO, x86 I/O ports); how each is named; physical or opaque frame names (*Physical names* A or C); typed cores and frames (*Alike cores*); how cores and time are granted between domains (for example a capability to a core with a budget and period, or a fixed schedule), what the core schedules and what a domain schedules within its slice (the stance of this section), and how the core takes the CPU back from a looping domain (M4) *(main session's call, from the cold read)*; what a domain is, H3: one address space or separate address-space, thread or dispatcher objects | [goals-and-hardware](../../research/goals-and-hardware/README.md) §4 (*Physical names*, *Alike cores*, *Leakage*); exokernel 1995; Xen 2003; seL4 manual | A cited source per claim; each option scored against S1 to S4 |
| C. Capabilities and authority | Representation (per-domain table, index, rights, derivation record); authority at boot (*Authority at boot*; the initial domain); kernel memory supplied by the caller and CPU-time accounting (*Accounting*); what a derivation records so revocation and restart can find everything | goals-and-hardware §4 (*Authority at boot*, *Accounting*, *Revocation*); seL4 manual (CNodes, untyped retyping, §2.4, §9); CHERI TR-941 | Cited sources and the spike (§4.5) |
| D. Domain structure | H1 against its alternatives; under the option chosen: creating a child domain; which capabilities it starts with; routing a domain's faults and unrecognised calls to a handler and the fallback (destroy); the crossings per call from a guest's application to its guest kernel, and what reduces them | Fluke, "Microkernels Meet Recursive Virtual Machines" (Ford et al., OSDI 1996); L4Linux, "The Performance of μ-Kernel-Based Systems" (Härtig et al., SOSP 1997); seL4 manual (fault endpoints, §6.2) | Cited sources and the spike (§4.5); cost figures cited with their machine and date, or marked unverified |
| E. Revocation | Which *Revocation* option or combination (visible request with a deadline, then forced; over a derivation tree); revocation in bounded, restartable steps; what a domain is told | goals-and-hardware §4 *Revocation* and §6 (bounded revocation); seL4 source and manual; Blackham 2012; Nevill; Hyperkernel §4.4 | Cited sources and the spike (§4.5) |
| F. Calls | The operations, including map and unmap in a domain's address space and the rights each needs; the register convention per architecture: call number, argument and result registers and their count, what the entry instruction clobbers (for example SYSCALL's use of RCX and R11), error return; batching (a list of operations in a frame the caller names) for mappings; where a preempted long call resumes; independence from the entry instruction (ADR 0004) | `intel-sdm` and `amd-apm` (SYSCALL, SYSRET); `arm-arm` (SVC); `riscv-isa-manual` (ECALL); `x86-64-psabi`, `arm-aapcs64`, `riscv-psabi`, `riscv-sbi` (calling conventions, for what a guest's compiler expects); Xen 2003 (multicalls, batched page-table updates) | Each architecture's own manual, quotes checked verbatim in `reference/text/` ([lesson docs-7](../../lessons/docs.md)) |
| G. Events and faults | How interrupts, timer expiry, revocation requests, child faults and notifications reach a domain (*Calls, events and interrupt delivery* options A to C and a, c): upcall, ring with notify, or polling; the event record; how a domain defers events, since it cannot mask interrupts in user mode (ADR 0004); fault delivery and restart (*Failure and restart*) | goals-and-hardware §4 (*Calls*, *Failure and restart*); Xen 2003 (event channels); seL4 manual (notifications, faults); Nemesis; exokernel 1995 | Cited sources |
| H. Messages between domains | H2 for messages: how two domains exchange a typed message from a shared frame and a notify event, against a message call in the core; whether any core primitive is needed, shown or refuted | seL4 manual (IPC, notifications); Barrelfish (URPC); goals-and-hardware §2 | Cited sources; H2's measures |
| I. Cores | Naming cores and keeping per-core state so *Multicore structure* options A to C stay open; what the interface must not assume about one core | goals-and-hardware §4 *Multicore structure*; Barrelfish; Nevill | Cited sources |
| J. Shaped and deferred | *Device sharing* (unit and naming), *DMA and the IOMMU*, *Leakage and interference*, the nine *Interposition* questions: what the interface fixes now because it is costly to add later (for example trap state per domain, room for a mediated path beside a direct one, physical-name exposure that colouring needs), and the named chunk or milestone that decides the rest | goals-and-hardware §4 and §6 | Each item answered or deferred with a reason and a named chunk |
| K. Fit | Each decision against S1 to S4, role 2 and trusted roles A to D; against the verification costs of goals-and-hardware §5 (bounded work per call, no allocation policy in the core, per-core state); the cost of changing it later | the parts above | Cited, or labelled reasoning |
| L. End to end | The interface walked through the whole system: (1) boot, where the initial domain divides authority between two guests; (2) a microkernel guest running its own servers and applications as child domains; (3) M4's typed message between two guests; (4) the shim seeing each crossing as an architecture-independent event (#7); (5) a later compatibility domain or virtualization-mode guest kind on the same ABI ([compatibility](../../research/compatibility.md); ADR 0004) | parts A to K; [architecture-landscape](../../research/architecture-landscape.md); [shim-layer](../../research/interposition-seed.md) | Each step names the operations and events it uses; a step the interface cannot express is a finding, fixed in the decision or recorded as a limit |

Claims follow [reference/README](../../../reference/README.md#citing-a-specification) and lessons docs-6 and docs-7: a feature claim from a manual's ungated section is labelled an architectural argument; quotes are checked verbatim in `reference/text/`. Every "measured here" claim points at a `log.md` entry with the command and output ([lesson docs-3](../../lessons/docs.md)).

### 4.3 What ADR 0007 decides

Decided: the resources and their names, how cores and time are granted, and what a domain is (H3) (B); capability representation, rights and derivation, authority at boot, kernel-memory and CPU-time accounting (C); the domain structure (H1) and fault routing (D); revocation (E); the call convention per architecture, error return and batching (F); event delivery, the event record and fault delivery (G); how a message is exchanged and which abstractions the core holds (H2) (G, H); the core-naming and per-core rules (I). Shaped and deferred: part J's items.

### 4.4 Items assigned to #6

The note answers, or shapes and defers with a reason and a named chunk, each of: [open-questions](../../research/open-questions.md) row 4 (resources multiplexed; capability representation and revocation; the call ABI per architecture; the shared event page or ring); the assignments-table rows naming #6 (*Multicore structure*, *DMA and the IOMMU*, *Revocation*, *Calls, events and interrupt delivery*, *Leakage and interference*, *Alike cores and memory*, *Accounting of kernel memory and CPU time*, *Device sharing*, *Authority at boot*, *Failure and restart*, *Physical names visible to guests*, *Interposition* questions 1 to 9); and the call-ABI points ADR 0004 and [privilege-model §7.3](../../research/privilege-model/7-fit-against-the-goals.md#73-decision-criteria-applied) hand to #6. *(main session's call)* The note has one table listing each item with its section and outcome.

### 4.5 The spike: `spikes/capability-model/`

Decided by the maintainer (2026-12-06): a host model of the bookkeeping, with no dependencies, shaped like [`spikes/testing/`](../../../spikes/testing/README.md) because `cargo xtask spike check` refuses a spike without a QEMU run and a binary target (`xtask/src/spike/metadata.rs`, "a spike needs at least one run"; log, 2026-12-06).

- **Library** (`src/lib.rs` and modules), `no_std`, no allocator, `#![forbid(unsafe_code)]`. Its tables live in fixed storage the caller supplies, which is the caller-supplied kernel memory under test. *(main session's call)* It models:
  1. a per-domain capability table and a derivation tree (derive with reduced rights, delete);
  2. revocation in steps, each with a work budget, restartable by re-issuing it;
  3. kernel objects created only from memory the caller supplies (a domain cannot create one without it);
  4. fault routing as part D decides it: under H1, creating a child from a subset of the parent's capabilities and routing a child's fault or unrecognised call to the nearest handler up the tree; under another option, routing to the handler the domain names; either way, destroying the domain when there is none. The plan drafts part D before this item is built. *(main session's call)*
- **Host tests** (`cargo test --lib` in the spike directory), with exhaustive checks over small cases (every interleaving of derive, delete, revoke step and restart up to a size the plan sets) and a small seeded generator written in the spike for larger runs. *(main session's call)* The properties:
  - (P1) the work per revoke step is at most its budget;
  - (P2) a revoke run in steps, with derives and deletes between steps, ends in the same table as a reference model that applies the same operations in the same order but does the revoke as one unbounded step at the point the stepped revoke completes. What a derive made between two steps does (refused, or allowed and swept by a later step, the race of Nevill Figure 2.3) is part E's decision, and the spike implements that decision; P2 is pass or fail for it. A design that cannot pass P2 is a finding the note records, and the chunk stops and asks the maintainer *(main session's call, from the cold read)*;
  - (P6) a re-issued revoke completes: under "refused" always, under "swept" once derives stop, within a number of steps the test states;
  - (P3) after a revoke completes, no capability derived from the revoked one remains;
  - (P4) creating a kernel object without supplied memory fails, and freed memory returns to its supplier;
  - (P5) a fault is delivered to the handler part D's option names (under H1, the nearest ancestor with a handler), or the faulting domain is destroyed and its capabilities and memory reclaimed.
  Each property has a negative case, a deliberately broken variant the test must reject ([lesson spikes-5](../../lessons/spikes.md)): the broken variants are `#[cfg(test)]` code in the test modules (for example a revoke step that ignores its budget), not Cargo features, so `spike check` builds one variant. *(main session's call)*
- **Binary and runs:** a small bare-metal binary that runs one scenario of the library (create two domains, derive, revoke in steps, route a fault) and prints its result before `SPIKE DONE`, printed only after the scenario passes. Runs on aarch64 and riscv64 under TCG with the CPU set explicitly ([lesson spikes-4](../../lessons/spikes.md)); its entry code states what it does not set up ([lesson spikes-2](../../lessons/spikes.md)). `unsafe` is confined as ADR 0006 rule 2 says; this is not a trial of the lint policy (`spikes/testing/` was one), so no negative lint cases are run. *(main session's call)*
- **Size and cuts:** about 350 lines for the library and about 250 for the binary (entry, serial output, exit, the scenario), tests not counted but kept to about 400; going over the library's 350 is a reason to cut, not to continue. *(main session's call, from the cold read)* Cut order, first cut first: the seeded generator (exhaustive checks stay); P4; P5. Revocation (P1 to P3 and P6) is cut last. Each cut is logged with what it leaves unshown. *(main session's call)*
- It stays in the repository after the chunk. Each run's command and output go in `log.md`, with the commit it ran on ([lesson specs-4](../../lessons/specs.md)).

### 4.6 ADR 0007

Version 0, which may change until M4 is shown (*decided by the maintainer, 2026-12-06*). *(main session's call, from the cold read)* The ADR is `Accepted` and, like every ADR, is not rewritten to change a decision ([docs/adr/README](../../adr/README.md)): its decisions (§4.3) change only by a superseding ADR. The details it marks as version 0 (the operation list, register assignments within the convention, event fields) may change in an M3 or M4 chunk's spec without a new ADR, as long as the decisions hold; the ADR says so in its text. It records:

- the decisions of §4.3, with the options given up and why;
- a table per architecture: the entry instruction, the register carrying the call number, the argument and result registers and their count, the registers the entry clobbers, and the error return;
- the operations, each with its meaning, the capabilities it needs and its errors, named but not numbered;
- the event record's fields and their sizes, and how a batched call passes its list;
- the glossary's names and the transcript mapping, by link to the note;
- part J's items with the chunk that decides each;
- what the decisions mean for ADR 0003's scenarios and role-2 goals, by its "rules out" rule.

It MUST NOT amend ADRs 0003 to 0006 or make an IOMMU or a virtualization feature required. If the evidence needs either, the chunk stops and asks the maintainer.

### 4.7 Decision criteria

In this order: (1) whether the option rules out a role-2 goal or a scenario of ADR 0003, and what is given up; (2) whether M3 can build it and M4's five demonstrations can be shown with it under QEMU on all three architectures; (3) the cost of changing it later (each §4 entry's "What is costly to add later"); (4) core crossings for the common operations (§4.2's measures); (5) what keeps verification possible (goals-and-hardware §5: bounded work per call, no allocation policy in the core, per-core state, fewest core object types and operations); (6) simplicity and readable names for a learner (goal role 1). The strict stance is H2, tested, not a criterion. *(main session's call)*

## 5. Requirements

- **014-R1** The note MUST cover parts A to L of §4.2, and each factual claim MUST cite a source or a logged command, or be marked unverified or reasoning.
- **014-R2** The note MUST give a glossary of the interface's names and map each name of the transcript's interface sketch (lines 476 to 596) to its replacement or say it was dropped, and why.
- **014-R3** Part F MUST give the register convention for each of x86_64, aarch64 and riscv64 from that architecture's own manual, with the entry instruction's clobbered registers, and MUST show the convention is independent of the entry instruction.
- **014-R4** The note MUST answer, or shape and defer with a reason and a named chunk, each item of §4.4, in one table.
- **014-R5** The note MUST compare each hypothesis H1 to H3 with its alternatives on the measures of §4.2 and state which option the evidence supports and why; it MUST assess each decided option against S1 to S4, role 2 and trusted roles A to D, and MUST state for each core abstraction it admits why guests cannot provide it safely.
- **014-R6** Part L MUST walk its five steps, naming the operations and events each uses, and record any step the interface cannot express.
- **014-R7** The spike MUST implement §4.5's library and host tests for P1 to P6 with a negative case each, or log each cut and what it leaves unshown; it MUST have no dependencies, and its library MUST forbid `unsafe`.
- **014-R8** The spike's runs MUST pass under `cargo xtask spike run capability-model` on aarch64 and riscv64, and its `README.md` MUST say what each run and the host tests showed and what the spike does not model.
- **014-R9** Every "measured here" claim MUST point to a `log.md` entry with the command, its output and the commit.
- **014-R10** ADR 0007 MUST contain §4.6's content, be `Accepted` in the same pull request and be listed in `docs/adr/README.md`; `open-questions.md` row 4 and the assignments-table rows naming #6 MUST say what it settled; `spikes/README.md` and `docs/research/README.md` MUST list the spike and the note. The roadmap changes only if an M-goal changes.
- **014-R11** No file under `xtask/` changes, and no code is copied from other projects or from the transcript (ADR 0001).

## 6. Cross-cutting concerns

- **`unsafe`:** spike only. The library forbids it; the binary's entry code, serial output and exit confine it as ADR 0006 rule 2 says, each block with a `SAFETY` comment. ADR 0007 sets no `unsafe` policy.
- **Privilege and trust boundaries:** the subject of the chunk: which domain trusts which (a parent its children's handlers, the initial domain over all), what the core trusts from a guest (call arguments, batched lists in guest frames, event-ring indices), and what stays trusted under ADR 0003's roles A to D. The note states each.
- **Architecture portability:** part F per architecture; everything else architecture-independent by design, which is what the shim needs (#7).
- **Concurrency and memory ordering:** the event ring shared between core and domain, and revocation across cores, are designed for (part G, part I), not run. The spike is single-threaded; the note says what it does not show about cores.
- **Interfaces and ABI:** ADR 0007 defines version 0 of the guest ABI; not frozen until M4 (§4.6).
- **Goals and scenarios (ADR 0003):** each decision is assessed (part K); the ADR follows the "rules out" rule. Under H1, the two-crossing cost hinders S3 for applications inside a guest kernel; the note states the cost in each H1 option and what reduces it.
- **Hardware and specification assumptions:** manuals in `reference/text/` cited by id, version and section; QEMU at the version `cargo xtask doctor` reports; no hardware claim beyond the manuals.
- **Testing level:** host tests (the spike's library) and QEMU (its runs). No CI change: `cargo xtask ci` builds the spike, and does not run it.
- **Performance:** not measured. Cost claims (two crossings, batching) are cited with their source's machine and date, or labelled reasoning.
- **Documentation:** the note, ADR 0007, the spike README, and updates to `docs/adr/README.md`, `docs/research/README.md`, `open-questions.md` and `spikes/README.md`; Corrections added to `architecture-landscape.md` or `shim-layer.md` if the note finds their claims wrong.
- **Policy changes:** none.

## 7. Alternatives considered

Rejected by the maintainer in the brainstorm (2026-12-06; log):

- **Decide every §4 entry now**, device sharing and DMA included: decides them before any guest has a device.
- **Split into two chunks**, the core interface and then devices, DMA, leakage and interposition: two ADRs, with the second likely to amend the first.
- **A library OS in one protection domain**: no hardware isolation inside a microkernel guest.
- **A QEMU spike of the ABI**, or **no spike**: the first adds little over the privilege-model spike for twice the size; the second leaves revocation and accounting on other systems' papers alone.
- **A full ABI with numbers in the ADR**: every adjustment while building would be an ADR amendment. **Shape only**: ADR 0004's convention requirement would be checked only in M3.
- **Deciding the domain tree, the stance and the domain shape up front** (the brainstorm and first grill answers): replaced in the grill by testing them as H1 to H3, so the decision rests on evidence (*maintainer, 2026-12-06*). The flat structure, a message call in the core, and separate address-space and thread objects are now alternatives in §4.2, not rejected.
- **Changing the spike runner** to accept a host-only spike: an `xtask` change inside a research chunk. **Property-test crates** (proptest): a dependency to fetch and review for tests exhaustive checks can do.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 014-R1 to R6 | Review (`review-sources`, `review-spec`) of the note against its sources; `review-conditional` (interfaces and ABI, architecture portability) on part F |
| 014-R7 | `cargo test --lib` in `spikes/capability-model/`, output logged; `review-code` on the spike, including each negative case |
| 014-R8 | `cargo xtask spike run capability-model` output, logged; `cargo xtask spike check` |
| 014-R9 | `review-docs` and lesson docs-3 |
| 014-R10 | ADR and index diffs; `cargo xtask check-docs` |
| 014-R11 | `git diff --stat main...HEAD -- xtask/` prints nothing; `review-security` on the spike |

## 9. Done when

- [ ] The note, the spike, ADR 0007 and the index updates are in the chunk's pull request (#92), merged on the go-ahead. Pending: the merge.
- [x] `cargo xtask ci` passes. On the branch after `main` took `serde_json` 1.0.157 (#98, PR #100), the full run exits 0, `cargo deny check` included (2026-12-08). Before that, every step passed on `eeacafb` except `cargo deny check`, which failed on RUSTSEC-2026-0649 and -0650 (`serde_json` 1.0.154, also on `main`).
- [x] M3's first chunk can start from ADR 0007 (ADR 0007 and its "What is left open, and where" list, which matches J.8's 31 items): it names the objects, operations, register convention per architecture, event record and revocation scheme, and the chunk that decides each deferred item.

## 10. Open questions

None.

## 11. Prior art and sources

Starting points, to be verified: the transcript (idea source only); goals-and-hardware §2's sources (exokernel 1995, Xok 1997, Xen 2003, seL4 manual and 2009 paper, Nemesis, Barrelfish, Arrakis, IX, CHERI TR-941, Hyperkernel, Theseus) and §6's (Blackham 2012, Nevill); Fluke (Ford, Hibler, Lepreau, Tullmann, Back and Clawson, "Microkernels Meet Recursive Virtual Machines", OSDI 1996); L4Linux (Härtig, Hohmuth, Liedtke, Schönberg and Wolter, "The Performance of μ-Kernel-Based Systems", SOSP 1997); Anderson, Bershad, Lazowska and Levy, "Scheduler Activations" (SOSP 1991), for threads scheduled by a domain within its slice; Baumann et al., "The Multikernel" (SOSP 2009), for dispatchers; the seL4 manual's TCB and VSpace objects; Kaashoek et al., "Application Performance and Flexibility on Exokernel Systems" (SOSP 1997), for Xok and ExOS; the manuals and calling-convention documents in `reference/text/`. Never code copied from other projects (ADR 0001).
