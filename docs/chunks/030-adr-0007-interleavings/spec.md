# 030: Do ADR 0007's destroy, revoke, derive and notify rules hold under interleavings?

- **Status:** Implemented (PR #185, 2026-12-22)
- **Kind:** research · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** ADR 0007 (chunk 014, PR #92) · **Decides:** ADR 0012 (M3 table serialisation and reclamation point)
- **Issue:** #93, the chunk issue (the pull request closes it; #182 is blocked by it)
- **Estimated size:** about 500 changed lines of documents (note and ADR) and about 900 lines of spike code, excluding tests (an estimate)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

The question: do the rules [ADR 0007](../../adr/0007-exokernel-interface.md) decided by argument (decisions 4, 7, 9 and 11) hold when two or three cores run them at once? Chunk 014's review found a blocker or should-fix cluster in rounds 7 to 9, nearly all a destroy or delete leaving a reference to freed memory, and its spike modelled no concurrency (ADR 0007, Consequences). M3's first build chunk (#182) builds the capability table on a lock structure and a reclamation point that the ADR leaves open (I.6), so the check comes first. The chunk produces a host-run model that enumerates every schedule of two or three cores over a table of a few slots, a research note with the result for each property, and the M3 lock structure the evidence supports.

## 2. Goals and non-goals

**Goals.**

- A list of properties (§4.1), each either shown to hold over every schedule of the model's bounds or given a counterexample schedule.
- A broken variant per property that the check rejects, so the check is known able to fail ([spikes-8](../../lessons/spikes.md)).
- The lock structure and the memory-reclamation point M3 should use, with the schedules that rule out the alternatives modelled (§4.3).
- Each counterexample written back as a change to the named ADR 0007 rule, in ADR 0012 (§4.6).

**Non-goals** (the template asks a spike to say what it leaves out, and why).

- **Weak memory.** The scheduler runs sequentially consistent interleavings of atomic steps. G.3's release, acquire and fence rules (`interfaces-1`) stay argued, not shown, and the note says so for each property that rests on them. *Why:* loom would add a dependency and a cold-cache fetch outside the sandbox, and covers C11 orderings, not the three architectures' models ([ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md)). A later chunk may add it for the notify word alone.
- **Multicore structure C** (a kernel per core, with messages) is not modelled: it is a different state machine (ownership and messages). The note records why it is left, and what A and B's results say about it (my call, §10).
- TLB shootdown, devices and IOMMU, the batch and alarm structures, time grants and accounting, and the retype and create-domain operations beyond their add to a table.
- Real addresses, page tables and the three architectures: slots and objects are small integers, so nothing here is architecture-specific.
- A performance measure. "Bounded" means a count of steps (I.6, E.3).
- Kernel code. The spike is never built on ([spikes/README.md](../../../spikes/README.md#rules)).

## 4. Reference-level design

### 4.1 Properties

*D* is the number of *X*'s descendants when the revoke starts (ADR 0007 and the note write it *N*; *N* here is only the notify attempt limit). Each property is checked on every reachable state, or for progress on every schedule, of every program set in §4.4. Names are the chunk's own (this chunk's numbers, not the capability-model spike's P1 to P6).

| ID | Property | ADR 0007 rule it tests |
|---|---|---|
| Q1 | **No dangling reference.** No live slot, mapping record or event-queue binding names an object whose memory has been freed (and so may be reused). | decisions 4, 7, 11; interfaces-2 |
| Q2 | **No add between the mark and the sweep.** When a domain's destruction finishes, no table of any domain holds a slot, record or copy that names it, and nothing was added to its table after the mark was set. | decision 7, E.5 |
| Q3 | **No lost, no duplicated notify record.** For each notify, its bits reach the guest (in the word, a record or an *unpublished* record); at most one notify record is unread in the ring at a time; the core's read-modify-write is bounded by *N*. | decision 9, G.3 item 3 |
| Q4 | **Revoke progress.** A re-issued revoke of *X* finishes in at most ⌈*D*/*B*⌉ steps that delete a descendant, against any stream of derives from other cores, and the steps without progress (a try-lock failing) cannot repeat without end. | decision 7, E.4, I.6 |
| Q5 | **Records are removed with the capability.** Delete, revoke and destroy units remove each mapping record and unbind each queue binding recorded in the deleted slot, and a delivery that races with the unbind never writes to the frame after the unbind returns. | decision 9, G.3 set event queue, interfaces-2 |
| Q7 | **No deadlock.** No schedule reaches a state where an unfinished core has no step it can take (a lock-order cycle, or a wait on a stop that cannot take effect). | I.6 (lock order is M3's), E.5 |
| Q6 | **Tree consistency.** After every step the derivation tree has one parent per live slot, no cycle, and each live slot's generation matches the references to it. | decision 4, 5, C.3 |

### 4.2 The model

*My call (§10):* the model has a table of 4 to 6 slots in each of two domains (the *owner* and a *child*), one memory-range capability that the child's object, table and page-table pages come from, and one frame capability carrying a mapping record and an event-queue binding. State holds: slot, parent, child list, generation, the domain's *being destroyed* mark, a per-object `freed` flag set by the sweep's last unit (an access to a freed object is the violation Q1 detects), the notify word, the ring's producer and consumer indices, the core's unpublished bits and last-record position, and the core's own producer index. A *reference* is a slot (index and generation) or a record. *(All of the following are the main session's calls.)*

- **Initial states** are a fixed set, not generated: a chain to the depth limit, a fan of children under one slot, and a mixed tree with a copy of the child's domain capability held by the owner; the note lists them. The depth limit and every bound the code enforces are reached by at least one (spikes-8).
- **A call is one invocation.** A stepped operation (revoke, destroy) in a program is a loop: it re-issues its call until the call returns *done* or *failed*, and each iteration is its own atomic call, so other cores' steps fall between iterations. A program of "at most 3 items" is 3 such calls or loops.
- **The guest is an actor too.** Besides calls, a core may take a **guest step** on memory the guest owns: swap the notify word to zero, store the consumer index, or store bits into the word (a context on another core notifying its own word, as interfaces-1 requires). Q3's checks and the unbounded-OR variant need these.
- **Locks** are modelled both ways: blocking, with Q7 detecting a state with no enabled step, and try-lock (a failed try returns *retry* or *not finished* without progress), which Q4's second clause tests.
- **A quiescent point** for a core is any step outside a call, and a core that has finished its program is quiescent for good (it is in user mode and holds no kernel reference). The reclamation variant (b) frees when every core has been quiescent since the destroy's last unit.
- **Alarms** are not modelled (§2): a destroy's alarm entries follow the same reclamation point as the object, and the note says so without a check.

A call is split into **atomic steps** at the points where the candidate structure's serialisation can be released: the walk to a marked slot, the mark, each add, each unit of a revoke or destroy, the free. The scheduler picks which core steps next, in every order, up to the bounds of §4.4; two cores never take a step at once. A schedule is the sequence of choices. The check is a depth-first enumeration with a visited-state set; a state is the whole model state plus each core's position in its program. Safety properties (Q1, Q2, Q5, Q6, Q7) are checked on each state. Progress (Q3's delivery, Q4) is checked on the state graph: each is violated by a **cycle** in which the revoker or consumer takes steps forever without finishing, under weak fairness (every core with an enabled step eventually takes one), found by a search for cycles of the visited-state graph; the derive stream that Q4's broken variant needs is a derive looped *K* times, *K* = ⌈*D*/*B*⌉ + 2, and a derive loop that never ends is a cycle.

### 4.3 The structures compared

For each of the following the model runs every property, and the note says which fail:

- **A, one lock** over all tables (its lock-order and try-lock variants do not exist; Q7 holds trivially): each call is a single atomic step (the reference; every property is expected to hold, which checks the properties, not the structure).
- **B1, one lock per domain table**: the lock ADR 0007 decision 7 names. A derive's ancestor walk and a revoke cross tables (I.6), so Q4 and Q6 are the properties it is expected to fail.
- **B2, one lock per derivation tree**, taken by every call that walks or changes the tree.
- **B3, hand-over-hand along the walk**, with a fixed lock order.

Each with a **reclamation point** variant: the free happens (a) at the destroy's last unit, immediately (the broken variant of Q1), or (b) only after every core has passed a quiescent point (a per-core counter the free waits on, as I.2 and decision 11 require). The note records which pair the evidence supports for M3 and what each costs in crossings and lock acquisitions per call (counted, not timed).

### 4.4 Bounds

Two cores for the full property set and three cores for Q1, Q2 and Q4 (the properties a third actor can change). A table of up to 6 slots per domain, the initial states of §4.2, derivation depth up to 3, revoke budget *B* of 1 and 2, notify limit *N* of 1 and 2, a ring of 2 records. A **program** is a sequence of at most 3 calls from the set: derive (into own and into the other domain, the latter through an insert window), delete, revoke step, destroy step, map, unmap, set event queue, notify, consume. The programs are generated, not hand-written; the number of schedules explored is logged for each run, and the run reports a bound it never reached (spikes-8's generator check). **Cap:** the visited set has a hard limit of 20 million states and the run aborts, printing that it did, if it reaches it (a run is never reported as complete when it was cut; a long run is capped in memory, started with a watchdog, and announced to the maintainer first). **Amended after measuring (maintainer approved).** A program is at most 3 calls only in the model's generator; the runs are bounded as follows, because two cores at length 3 cost about 7 to 10 hours per (*B*, *N*, ring) combination per row and about 1,000 hours over the rows (measured by a stride sample, in the log). Two cores run every property at program length 2, *B* in {1, 2}, *N* in {1, 2}, ring in {1, 2}. Three cores run Q1, Q2 and Q4 at program length 2 with *B* = 1 only. The note's bounds table (R8) states that program length 3 is not covered, for any property. The reduction order below still applies if a run is cut at these bounds. **Amended after the three-core run (maintainer approved, 2026-12-22).** Q4 on three cores was cut at the state cap in every row and under both fairness readings (the run set its cap to 3 million states with `INTERLEAVINGS_STATE_CAP`, below the 20 million above; the default is what half of 4 GiB holds); it gets no verdict, and the note and ADR 0012 say so. Q1 and Q2 on three cores ran to completion.

If a run is cut, the bounds are reduced in this order: *N* and *B* to one value each, then the ring to 1 record, then program length 3 to 2 for three cores; R8's table lists what was reduced.

### 4.5 Broken variants

One per property, each a switch in the model that the check MUST reject with a counterexample schedule printed: the mark set outside the table serialisation (Q2); the free before the quiescent point (Q1); an unbind not serialised with a delivery (Q5); the notify gate removed, then the OR unbounded (two variants, Q3); a derive swept instead of refused with a stream of derives (Q4, a cycle); a try-lock revoke that is not fair against derives (Q4, second clause); a delete that re-attaches children to a deleted parent (Q6); two locks taken in opposite orders (Q7).

### 4.6 The choice rule and the ADR

*Decided by the maintainer (grill).* If more than one structure passes every property with its reclamation variant (b), the structure for M3 is the first that passes in the order A, B2, B1, B3 (the least code first); the note states what the choice costs in cross-core contention, counted as lock acquisitions per call, not measured. The reclamation point is (b), or the first alternative the note shows safe if (b) fails. ADR 0012 records the structure, the reclamation point and the amended rules, and is accepted with this spec. It does not supersede ADR 0007 as a whole: it replaces only the named items, and says so. A partial replacement has precedent: [ADR 0008](../../adr/0008-riscv64-atomics.md) amends ADR 0003's riscv64 row only, and the ADR index lists it as such. ADR 0007's sentence "only a new ADR that supersedes this one changes a decision" is read as: the new ADR names the items it supersedes *(main session's call)*.

## 5. Requirements

- **030-R1** The spike MUST enumerate every schedule of two cores, and of three cores for Q1, Q2 and Q4, of every program in §4.4 (three-core Q4 excepted, as §4.4 says it was cut), and MUST report each property as holding or give a counterexample schedule.
- **030-R2** The spike MUST include one broken variant per property of §4.1 (two for Q3, and for Q4 both clauses) that its check rejects, and a test MUST fail if a variant is accepted.
- **030-R3** The spike MUST run structures A, B1, B2 and B3 with both reclamation variants, and the note MUST state for each combination which properties hold.
- **030-R4** The spike's model library MUST be `#![forbid(unsafe_code)]`, use no external crate and be tested on the host. `cargo xtask spike check` needs a declared run and one bare-metal `no_main` binary, so the spike also has a stub binary and one run, copied in shape from [`spikes/crate-layout/`](../../../spikes/crate-layout/README.md), built and never booted; the stub's entry symbol is the spike's only `unsafe`, in one `allow(unsafe_code)` module. The spike is outside the workspace (spikes/README.md).
- **030-R5** The note MUST cite every claim to a source or to a logged command's output (docs-3); each claim about weak-memory ordering that the scheduler cannot show MUST be marked *unverified here* with the rule it rests on.
- **030-R6** The note MUST state the M3 lock structure and the reclamation point the evidence supports, by §4.6's rule, and for any rejected combination the schedule that rules it out.
- **030-R7** ADR 0012 MUST be written whether or not a property fails. For each counterexample against a rule of ADR 0007 it MUST restate only that rule's amended text and say it replaces that item; ADR 0007 gets an annotation pointing to it, as its two existing annotations do.
- **030-R8** The note MUST list, for each of Q1 to Q7, the model's bounds (§4.4) and what the bounds do not cover, and MUST NOT claim a property for sizes beyond them.
- **030-R9** The spike's README MUST say what it shows and its Not modelled list, and the list MUST be compared with the note's "what the spike implements" list bullet by bullet (spikes-8).
- **030-R10** `docs/research/README.md`, `spikes/README.md` and ADR 0007's follow-up list MUST link the new note, spike and ADR.

## 6. Cross-cutting concerns

- **`unsafe`:** none in the model library; the stub binary's `#[unsafe(no_mangle)]` entry only (R4).
- **Privilege and trust boundaries:** the model's guests are hostile: a program is any sequence of calls in §4.4's set, so a guest that derives in a loop, destroys through a copy, or notifies in a tight loop is in the set.
- **Architecture portability:** n/a, slots and objects are integers; the note says which rules are per-architecture (the OR on x86_64 and aarch64 without LSE, interfaces-1) and leaves them to a later check.
- **Concurrency and memory ordering:** this chunk's subject. Sequentially consistent only; ordering rules unverified here (§2).
- **Interfaces and ABI:** a counterexample can change ADR 0007 decisions 4, 7, 9 or 11; no layout or number is fixed here.
- **Goals and scenarios (ADR 0003):** a fix that adds a wait to a destroy or revoke could weaken S4 ("needs no cooperation"); the note checks each fix against S1 to S4.
- **Hardware and specification assumptions:** none beyond sequential consistency; the cited memory-model sections (`intel-sdm` Vol. 3A §11.2.2, `arm-arm` §B2.3, `riscv-isa-manual` Vol. I §3.1, as I.6 cites) are read in `reference/text/` before the note repeats them.
- **Testing level:** host unit tests in the spike (`cargo test --lib`, spikes-7); no QEMU run.
- **Performance:** a count of steps and lock acquisitions per call, not time.
- **Documentation:** the note, the spike README, ADR 0012 or an annotation, the index entries of R10.
- **Policy changes:** none.

## 7. Alternatives considered

- **loom**, or loom for the notify word only: rejected for this chunk (§2). **TLA+ or another external model checker:** adds a tool the host does not have and a second language for M3 to read.
- **Extend `spikes/capability-model/`:** rejected: it is `no_std` with QEMU runs, and a concurrent model would change its README's claims.
- **Check only the four issue properties:** rejected; Q5 and Q6 are where chunk 014's round 7 to 9 blockers lay (interfaces-2).

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R3 | `cargo test --lib` in the spike: the schedule counts and each property's verdict per structure, output in `log.md` (three-core Q4 has no verdict: §4.4 amendment) |
| R2 | the same command: each broken variant prints `rejected` with its schedule |
| R4 | `cargo xtask spike check` (builds the stub, runs `cargo deny`); the library's `forbid(unsafe_code)`; a grep for `unsafe` in the spike's `src/` that finds it only in the stub (the paths named in the plan) |
| R5, R6, R7 | `review-sources`; `review-spec` for R7 against the ADR |
| R8, R9 | `review-spec`: the bounds table and the two lists compared |
| R10 | `cargo xtask check-docs` |

## 9. Done when

- [x] the spike runs and each property has a verdict per structure, logged with its command and commit (three-core Q4 excepted: cut at the state cap, no verdict, per the §4.4 amendment)
- [x] each broken variant is rejected (nine variants, each rejected by a test in `variants::tests`; `cargo test --lib --release` 72 passed, 3 ignored)
- [x] the note and ADR 0012 (or the annotation) state the M3 structure and reclamation point
- [x] `cargo xtask ci` passes; `review-sources`, `review-spec`, `review-docs`, `review-code` and `review-security` have no open blocker (full `cargo xtask ci` exit 0 after the lessons commit; no blocker in any round)
- [ ] #182's issue text is updated to the chosen structure, if it names one (pending: the maintainer updates #182; this session could not run `gh`)

## 10. Open questions

None. Settled in the grill: structure C is left out (§2, main session's call); partial replacement of ADR 0007's items (§4.6); the model's size (§4.2, §4.4), with Q1, Q2 and Q4 on three cores.

## 11. Prior art and sources

- [ADR 0007](../../adr/0007-exokernel-interface.md) decisions 4, 5, 7, 9, 11, and Consequences; the note [exokernel-interface/](../../research/exokernel-interface/README.md): C.3, E.3 to E.5, G.3 items 1 to 3, I.2, I.6, J.8.
- Nevill, *An Evaluation of Capabilities for a Multikernel* (ETH Zurich master's thesis) §2.1, §3.1 (as the note cites it); Blackham 2012 §2.1, §3.3 to §3.4. Both are read in `reference/` or fetched from the publisher before the note cites them.
- [`spikes/capability-model/`](../../../spikes/capability-model/README.md): the sequential model this one extends; its types are re-written, not copied between spikes.
