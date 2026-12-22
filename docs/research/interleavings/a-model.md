# a. The properties, the model and its bounds

Status: Draft (2026-12-21). Part of [the interleavings note](README.md); not a decision.

## a.1 What is checked, and from which rules

[ADR 0007](../../adr/0007-exokernel-interface.md) decided its capability, revocation, event and core rules by argument. Its Consequences section says the capability-model spike shows "any concurrency" not at all and that "those are M3's" (ADR 0007, Consequences, "What the spike shows"). The rules under test, by their numbers in ADR 0007's list of decisions:

- **Item 4, capabilities.** One flat table per domain; a delete "re-attaches the capability's children to its parent", except for the refusals *has children* and *use destroy*; a capability is named by slot and generation (item 5).
- **Item 7, revocation.** Revoke is "in bounded restartable steps; each call does at most *B* units and returns *not finished* until done; a re-issued revoke completes within ⌈*N*/*B*⌉ steps that make progress". "While a revoke is unfinished, a derive, a retype or a domain creation below its target is **refused**, not swept." A destroy sets a mark; "every add to the domain's table ... is made, under that domain's own table serialisation, so no add completes after the mark and before the sweep; the lock structure is M3's".
- **Item 9, events.** A record about a domain is "kept in that domain's own table"; a notify makes "at most *N* attempts at the OR, then holds its bits in the core"; one notify record is unread at a time; and every core write to a queue frame is made "under the per-queue serialisation after checking the binding; unbinding takes the same serialisation".
- **Item 11, cores.** "The core frees an object it keeps (a table, a domain object, a per-queue lock, alarm entries) only after every core has passed a point at which it can hold a reference to it ... and the mechanism is M3's." The three multicore structures "stay open".

The arguments are in the note [`exokernel-interface/`](../exokernel-interface/README.md): C.3 (delete and re-attachment), E.3 (revoke in steps), E.4 (a derive between two steps: refused or swept), E.5 (destroying a domain), G.3 items 1 to 3 (the queue's ordering, per-queue serialisation, the notify word) and I.2 and I.6 (what the interface must not assume about one core; tables across cores). I.6 compares three structures: A, a big lock; B, fine-grained locks ("a lock per derivation tree, or hand-over-hand locking along the walk; deadlock order is M3's"); and C, a kernel per core (I.6, table).

## a.2 The properties

Each safety property is checked on every reachable state of every schedule; each progress property on the state graph (a.3). The wording is the model's check, which is narrower than the sentence in the first column in the places the third column names.

| ID | Property | What the spike checks, and where it is narrower than the sentence | Rule under test |
|---|---|---|---|
| Q1 | No live slot, mapping record or event-queue binding names an object whose memory has been freed (and so may be reused). | `q1_no_dangling` in `src/invariants.rs`: a live slot in a freed domain's table, a live slot naming a freed domain, a record or binding in a freed table, or a *stale* mark. The *stale* mark is set when a step touches the table of a freed domain (`State::touch`): a derive's add and the lookup call `Peek` do. The freed object is a domain object with its table; page-table pages, alarm entries and the per-queue lock are not modelled. | item 4; items 7, 11; C.3, E.5, I.2 |
| Q2 | When a domain's destruction finishes, nothing names it, and nothing was added to its table after the mark. | `q2_no_add_after_mark`: no live slot carries the *added after the mark* flag (set by any add made while the mark is set), and once the sweep's last unit has run no slot of any table is a copy of the domain capability or lies in its table, and no record or binding is in its table. | item 7; E.5, I.6 |
| Q3 | No lost, no duplicated notify record. Every notify's bits reach the guest (in the word, an unread record or the core's held bits); at most one notify record is unread at a time; no run of the OR makes more than *N* attempts. | `notify::q3`: a ledger of every bit sent (kept by the checker, not part of the protocol) must lie in the bits the guest has taken, the word, the core's held bits, an unread record, or a notify call still under way; at most one unread record; no run above *N*. Delivery of held bits at a later publish point is judged as progress (Q4's cycle search on a notify or consume left pending). | item 9; G.3 item 3 |
| Q4 | Revoke progress. A re-issued revoke finishes in at most ⌈*D*/*B*⌉ calls that delete a descendant, against any stream of derives from other cores (clause 1); calls without progress, a try-lock that fails, cannot repeat without end (clause 2). | `progress.rs`: clause 1 is the count of revoke calls that delete a descendant against `bound(D, B)`, plus a fair cycle in which the revoker re-issues without end; clause 2 is a fair cycle in which the revoker's steps are try-lock retries or in which the revoker never steps because a lock it waits for is held again and again. Two fairness readings are used (a.3). | item 7; E.3, E.4, I.6 |
| Q5 | Delete, revoke and destroy units remove each mapping record and queue binding recorded in the deleted slot; a delivery that races with the unbind never writes to the frame after the unbind returns. | `q5_records_removed`: every live record and binding is backed by the live frame slot at the generation it was made from, and no delivery has set the *late write* flag (a delivery that remembered the frame it was bound to and wrote after the binding had gone). | item 9; G.3 item 2 |
| Q6 | After every step the derivation tree has one parent per live slot, no cycle, and every parent link's generation matches the parent. | `q6_tree_consistent`: each parent link points to a live slot at the recorded generation; each slot is in exactly its parent's child list; no cycle through the parent links. | items 4, 5; C.3 |
| Q7 | No deadlock: no schedule reaches a state where an unfinished core has no step it can take. | The explorer reports an unfinished state with no enabled step. The second form in the sentence the property was written from, a wait on a stop that cannot take effect, is not reachable: contexts and their stops are not modelled (a.4). | I.6, E.5 |

## a.3 The model: what the spike implements

The bullets of this list and of a.4 are compared one by one with the spike README's lists, so each bullet states one fact. The facts are from `spikes/interleavings/src/` as of 2026-12-21.

**State.**

- Two domains, the owner (0) and a child (1); a flat slot array of 6 slots per domain, 12 in all (`model.rs`: `NDOM`, `SLOTS_PER_DOM`). A slot holds: its kind (empty, memory range, frame, or domain by index), parent and its generation at link time, first child and next sibling, its own generation (raised each time the slot is emptied), rights, the *revoke in progress* mark, an *original* flag, and an *added after the mark* flag (checker only).
- Per domain: the *being destroyed* mark, a *destroyed* flag set by the sweep's last unit, a *freed* flag, the checker's *stale* flag, the insert-window flag (open in every initial state), the slot of the original capability, and the slot of the copy through which the first destroy came.
- Mapping records (room for 4) and one event-queue binding per domain, each naming a frame slot and its generation. A record or binding is a reference in the sense of Q1 and Q5.
- Slots, objects and records are small integers; the maximum derivation depth is 3 (`MAX_DEPTH`); the generation is a `u8`.
- The notify state: the word, the ring's producer index as the guest sees it, the consumer index, the core's unpublished bits, the position of the last notify record written, the core's own producer index, and the *late write* flag.

**Initial states** (fixed constructors in `model.rs`, not generated).

- `base`: a memory range in slot 0, the child's original domain capability in slot 1 and a frame in slot 2, the last two children of the range.
- `chain`: base plus frames in slots 3 and 4 below slot 2, so a chain reaches depth 3.
- `fan`: base plus six frames, slots 3 to 8, all children of slot 2 (owner slots 3 to 5, child slots 6 to 8).
- `mixed`: base plus a frame in slot 3, a copy of the child's domain capability held by the owner in slot 4, and a frame in slot 6 (the child's table) with a mapping record and an event-queue binding.

**Operations**, sequential, in `model.rs`.

- Derive: refuses in this order a bad or occupied slot, a closed insert window of another domain, a destination domain being destroyed, a source that is a copy of a domain being destroyed, a source whose chain of parents reaches a revoke mark (*revoke in progress*), a source at the depth limit, a missing derive right, and rights beyond the source's; otherwise adds the slot as a child of the source.
- Delete: fails with *use destroy* on an original capability and *has children* on a memory range with children; otherwise re-attaches the slot's children to its parent, removes the records and bindings recorded in it, and raises the slot's generation.
- Revoke call: sets the mark on the target, then deletes up to *B* descendants, leaves first, each a plain slot removal, except that a descendant naming a domain not yet destroyed is destroyed one unit at a time; returns *done* and clears the mark when no descendant is left, otherwise *not finished*.
- Destroy call: the first unit sets the mark and records the copy slot if the call came through a copy; each unit removes one copy of the domain capability from any table except the recorded one, then one slot of the domain's own table (with its records and bindings); the last unit removes the recorded copy and the original and sets *destroyed*. A destroy of a destroyed domain returns *done*.
- Map (adds a record), unmap (removes one) and set event queue (binds), each refused on a domain being destroyed.

**Programs and calls.**

- A program is at most 3 calls (`MAX_ITEMS`) from a pool; a run has at most 3 cores (`MAX_CORES`). Programs are generated by enumerating every sequence from the pool, for every tuple of cores, with no symmetry reduction.
- A stepped call (revoke, destroy) is one item that its core re-issues until the call returns *done* or an error; each re-issue is its own call and other cores' steps fall between.
- The table pool (`Pool::full`) has 12 calls over fixed slots: derives from slot 2 into slots 5, 9 (the child's table, through the window) and 10, delete of slots 2 and 3, revoke of slots 2 and 0, destroy of domain 1 through the original and through the copy in slot 4, map of slot 2, unmap of record 0, set event queue on slot 2. The slot numbers are those every initial state has in common.
- A separate lookup call, `Peek`, reads a slot with no lock held and then touches its table; it is in no pool and is used where Q1 needs an access outside the locks.
- The notify pool is separate and has no table calls: two notifies with different badges, `Consume`, `GuestSwap`, `GuestStoreCons` and `GuestOr`.

**Atomic steps and the locks** (`steps.rs`, `locks.rs`).

- Structure A: one lock over everything, so a call, or one iteration of a re-issued call, is one atomic step.
- Structures B1 (a lock per domain table), B2 (a lock per derivation tree, named by its root slot, plus the destination table's lock for an add) and B3 (a lock per slot, over the slots a call reads or changes, the ancestor path of a derive's source included). A call is a sequence of steps: a derive has a *check* (every refusal, with the ancestor walk) and an *add*; a revoke call has a *mark*, one step per unit and a *finish*; delete, map, unmap, set event queue and a destroy unit are one step. A step takes at once every lock it needs and has not taken; the call holds what it took to its last step (two-phase locking).
- Lock modes: *blocking* (a step whose locks another core holds is not enabled) and *try* (it gives up what the call holds and the call starts again, a *retry* with no progress).
- The reclamation point: *immediate* frees a destroyed domain's object at the destroy's last unit; *quiescent* frees it when every core that was inside a call at that unit has left it, with a core outside a call and a core whose program is finished counting as already quiescent. The model keeps the set of cores yet to pass, not a counter, so equal states merge.
- An unbinding call (delete, destroy, set event queue, and a revoke after its first step) does not run while a delivery holds the per-queue lock, in every lock mode and every structure.

**Notify and the guest** (`notify.rs`; G.3 items 3 and 4 as the numbered steps in the file's header).

- A notify is one call under a per-queue lock taken at its start (a second notify waits). If the core holds unpublished bits, a publish run of at most *N* attempts at the OR comes first. The OR is a load then a compare-and-swap, each its own step, and the swap fails if the word changed in between (the x86_64 loop).
- A failed run puts the bits in the core's unpublished bits (the variant with no unpublished path drops them). The record gate then loads the consumer index (C1) and writes a record only if none is outstanding by the modulo-2^32 comparison of G.3 item 3; on a full ring it drops the record and sets the overflow mark; an *unpublished* record clears the held bits and a dropped record does not. The record write and the producer-index store are two steps (C2, C2B).
- A delivery remembers the frame its queue was bound to when it began and checks the binding at the record write and at the producer-index store; a binding gone or replaced sets *late write*.
- The guest is an actor: `Consume` is G3 (load the producer index, read the records, store the consumer index, then swap the word to zero, one step each); `GuestSwap`, `GuestStoreCons` and `GuestOr` (a store of bits into the word, a context notifying its own word) are single steps and are the toys' pieces of it.

**The explorer** (`explore.rs`, test-only).

- A depth-first enumeration of every choice of which enabled core steps next, over the whole state (the model state, each core's position, call state, reclamation wait, queue and notify progress), with a visited set that also holds the number of schedules from each state. Two cores never step at once.
- A state cap of 20 million, lowered to what a 4 GiB budget holds at the entry size, and a wall-clock deadline. A run that reaches either is reported as *cut* and gives no verdict. The explorer also reports the bounds the run reached and the locks taken per call.
- Safety (Q1, Q2, Q3's ledger, Q5, Q6) is checked on each state; Q7 on each unfinished state.

**Progress** (`progress.rs`, test-only).

- The state graph is built from every enabled step, and cycles are found as strongly connected components. A cycle is a failure only if a run can stay in it fairly, under one of two readings, always named with the verdict. *Eventually* is the wording of the rule the properties were written from, "every core with an enabled step eventually takes one": a core enabled in some state of the component steps within it. *Weak* is the textbook reading: a core enabled in every state of the component steps within it. The two give different Q4 verdicts for a blocking lock, because a revoker waiting for a lock is not enabled in every state.
- Q4's derive stream is a program of derives and deletes into distinct empty slots of both tables (at most four derives), sized from ⌈*D*/*B*⌉ + 2, and an endless stream (derive then delete, looped) that makes the cycle. One stream core runs against the revoker, from base-like initial states.

**Variants** (`variants.rs`): nine broken variants, each a switch read by the steps: the destroy's mark taken with no lock (Q2); the free at the last unit though the point is quiescent (Q1); an unbind that does not wait for a delivery (Q5); the record gate removed, and the OR without the limit *N* (Q3); a derive accepted under a revoke mark and left to the sweep (Q4, clause 1); a revoke that uses try-lock while the other calls block (Q4, clause 2); a delete that re-attaches children to a parent it read before it let go of its locks (Q6); a derive that takes the destination table's lock and then the source's (Q7). The check of each is whether the explorer or the cycle search rejects it and prints a schedule.

## a.4 What the spike does not model

Each is a reason a verdict is silent on something the interface contains.

- Weak memory: every step is sequentially consistent (a.6).
- Multicore structure C, a kernel per core with messages (a.7).
- TLB shootdown, address-space tags, and the freeing of page-table pages.
- Devices, the IOMMU, interrupt bindings and masking, and the pending flag, the mask and the upcall (G.3 items 4, C3 to C5 and G1, G2): the notify model has no flag and no mask.
- Contexts, their stops, and the wait and resume calls: the destroy's "stop the contexts, and run no later unit until every stop has taken effect" (E.5) is absent, so the destroy has no step that waits.
- Alarms: a destroyed domain's alarm entries follow the object's reclamation point (ADR 0007 item 11) without a check.
- Time grants, carved amounts, accounting, and the retype and create-domain calls beyond their add to a table: the only carve-like refusal is a memory range's *has children*. The destroy deletes a domain's memory ranges as plain slots, not "revoke it and then delete it" (E.5).
- Bind interrupt, set timer and set handler as adds; the adds modelled are derive (into the own table, and the other domain's through the window), map and set event queue.
- The batch structure and the validation of what a guest passes (F.6).
- Real addresses, page tables and the three architectures: nothing here is architecture-specific.
- Performance: "bounded" is a count of steps, and locks per call is a count, not a time.
- Kernel code: the spike is never built on.
- A fixed bound on a delete's work (C.3 leaves it open for M3): the model's delete re-attaches all children in one step.
- More than one event queue, several contexts per domain, sequence numbers and wait; the queue and the notify model have one queue (the child's) and one guest.
- A hostile guest's arbitrary stores to the consumer index (G.3 item 3 argues it misleads only itself); the guest's stores are the consumer index stored by the guest's own protocol steps, a store of bits into the word, and a swap of the word.
- Publish points other than a delivery (an upcall, a resume, the guest's core calls): the held bits are published at the start of the next notify, the only publish point present.
- A lock acquisition that is not atomic with the step it belongs to: a step takes all its locks at once, so a deadlock arises only between steps, and a torn read inside a step (a derive's ancestor walk read with no lock while another core writes) cannot happen; only the gap between a derive's check and its add is modelled.
- A fair or unfair lock as a mechanism: fairness is a reading of the cycle search (a.3), not a lock's behaviour.
- Index wrap-around: the ring's indices start at zero and a bounded run does not reach 2^32, so the modulo-2^32 comparison of the gate runs but never wraps.
- Generation wrap-around: the generation is a `u8`, and a bounded run raises a slot's generation only a few times.

## a.5 The bounds, per property

*The bounds the code enforces* are the maxima in `src/`: 2 domains with 6 slots; 4 records; depth 3; 3 cores; programs of 3 calls; ring of at most 2 records (`MAX_RING`); a state cap and a deadline. *What a run used*, the program length, the *B* and *N* values, which initial states and how many program sets and states were visited, is in part b, which will give it for each verdict. Until then a statement here is about the code's limits, not about a run. A verdict is a claim only for sizes at or below these, and for a program set the pool contains.

| Property | The code's bounds | What they do not cover |
|---|---|---|
| Q1 | The table pool and `Peek`; the four initial states; structures A, B1, B2, B3 with both reclamation points; 2 and 3 cores; the free of a domain object and its table. | Any other access to freed memory than a derive's add and a `Peek` (a record or binding is read by the invariant, not by a call); the freeing of page-table pages, alarms and the per-queue lock; a reference held across calls by a core that has left its call, and quiescent points defined other than "outside a call" (a core inside a guest, or one that is idle, is simply outside a call). The result says nothing about reclamation of anything but a domain object. |
| Q2 | The adds present: derive into the own table, derive into the other table through the window, map, set event queue; domain 1 destroyed through the original or through the copy in slot 4 of `mixed`; 2 and 3 cores. | Retype, create domain, bind interrupt, set timer and set handler as adds; a destroy racing with another destroy of a different domain (there is one child domain); a domain with more than the one copy of its capability the initial states contain. |
| Q3 | One queue, one guest context, one notifying core in a pool of two badges (1 and 2) and a guest badge (4); *N* of 1 and 2; a ring of 1 and 2 records; two cores; the notify pool only, from the `base` state. | Three cores on the notify pool (the property is a two-core one here); more than one queue or context; a notify interleaved with a table call that unbinds the queue, except in program sets that put a notify and a table call together by hand (the table pool has no notify call; part b lists which such sets were run); a full ring beyond a one-record or two-record drop; a hostile consumer-index store; the pending flag and mask; delivery at a publish point other than a notify; wrapped indices. Held-bit delivery is judged by the cycle search (a.3), whose scope is Q4's. |
| Q4 | *D* up to the fan (the largest tree in an initial state: eight descendants of slot 0 in `fan`); *B* of 1 and 2; one derive-stream core against a revoker, and the endless stream, from base-like initial states; both fairness readings, always named. | *D* beyond the initial states; *B* beyond 2; more than one stream core; a stream that derives into slots other than 5 and 9 or that mixes deletes of the revoke target's ancestors (the variants' programs do some); three cores (the property is one of the three-core runs; part b says whether it was run); any fairness reading other than the two named. |
| Q5 | The records and bindings in the initial states and the ones the pool adds; one delivery at a time per queue; an unbind by delete, revoke, destroy or set event queue. | More than the 4 records; the interaction with the pending flag and an upcall's save-area writes (G.3 item 2 lists them as writes under the same serialisation; they are not modelled); a replaced queue's delivery to the "current queue" instead of dropping (the model sets *late write* if the bound frame changed; it does not model the fall-back to the new queue). |
| Q6 | 12 slots; depth up to 3; deletes, revokes and destroys over the four initial states; both reclamation points. | A depth above 3; more than 6 slots per table; slots reused many times (the generation is a `u8`); tree changes by retype, create domain or carve (C.3); a fixed bound on a delete's children. |
| Q7 | The locks the four structures take per call; blocking mode; the opposite-order variant on B1. | A deadlock between locks taken inside one step (a step takes its locks at once); a lock taken in a different order by a call not in the pool; a wait on a stop (not modelled); the per-queue lock beyond its notify and unbind use; the conclusion for a lock structure with more locks than the four. |

The cap in force is the smaller of 20 million states and what 4 GiB holds at the visited set's entry size. A run that reaches it, or its deadline, is cut and has no verdict. When a run's bounds were reduced to fit, part b lists which and says which verdicts are for the reduced bounds. This note does not claim any property for a size beyond the table above (R8).

## a.6 Weak memory: claims that rest on a rule the model cannot show

The scheduler enumerates sequentially consistent interleavings of atomic steps. An outcome that needs a store buffer or a reordering is not in it. The rules the interface relies on are quoted below; each claim that rests on one is *unverified here*: the model does not check it, and where the specification text was not read here the entry says so.

On x86_64, Intel SDM 325462-093 Vol. 3A §11.2.2 ("Memory Ordering in P6 and More Recent Processor Families", read here, p. 11-7) states: "Reads may be reordered with older writes to different locations but not with older writes to the same location"; "Writes to memory are not reordered with other writes", with exceptions for non-temporal stores and string operations; "Reads or writes cannot be reordered with I/O instructions, locked instructions, or serializing instructions"; and "Locked instructions have a total order". A sequentially consistent model has no read passing an older write, so it contains no outcome that x86_64 allows and an SC interleaving does not exclude.

On riscv64, RVWMO orders two accesses by one hart in the global order only by the rules of §3.1.1.3, "Preserved Program Order" (`riscv-isa-manual` 20261127 Vol. I, read here): among them "There is a FENCE instruction that orders a before b" (rule 4), "a has an acquire annotation" (5), "b has a release annotation" (6), "a and b both have RCsc annotations" (7), "a is paired with b" (8), and the address, data and control dependencies (9 to 11). Section 3.1 says "memory instructions from another hart may observe the memory instructions from the first hart being executed in a different order".

On aarch64, `arm-arm` (DDI 0487; the manifest does not confirm the issue letter) §B2.3, "Ordering requirements defined by the formal concurrency model", introduces the ordered-before relations from which the model's requirements follow (its introduction was read here). The acquire and release rules of §B2.6.10 and the exclusives of §B2.12.5 are cited by note G.3 item 3 and were not re-read for this note.

| # | Claim | Rule it rests on | Where the model touches it |
|---|---|---|---|
| W1 | A derive on another core sees a revoke or destruction mark set before its walk: the mark is written, and the walk reads it, under one lock. | A lock taken with acquire and given up with release (G.3 item 2 states this for the per-queue lock; note I.6, table, row "Mark seen by a derive on another core", for a table lock, citing the three architecture sections above). Each architecture's lock instructions and ordering: *unverified here*. | The model's lock is a mutual exclusion; two steps under it are never concurrent, so the claim is assumed, not shown. |
| W2 | The guest that loads the producer index with acquire sees the records the core wrote before storing it with release; the core that loads the consumer index with acquire does not overwrite a record being read (G.3 item 1). | x86_64: no load-load and no store-store reordering (§11.2.2, read here); riscv64: rules 5 and 6 (read here); aarch64: Load-Acquire and Store-Release (§B2.6.10, not re-read). *Unverified here.* | The record write and the producer-index store are two steps (C2, C2B) with no reordering between them. |
| W3 | The core's OR and the guest's swap, both acquire and release, give the order the gate relies on: the guest's swap after its store of the consumer index, and the core's C1 load after its OR (G.3 item 3, "the guest's swap came after the OR in the word's order of modifications"). | x86_64: locked instructions order loads and stores both ways and have a total order (§11.2.2, read here); riscv64: `AMOOR.D.aqrl` and `AMOSWAP.D.aqrl` carry both annotations (rules 5 to 7; the Chapter 5 text G.3 quotes was not re-read); aarch64: `LDSETAL` and `SWPAL` (§C6.2.231, §C6.2.467, not re-read). *Unverified here.* | The OR is a load and a compare-and-swap, each one step; the swap is one step; each is sequentially consistent. |
| W4 | The pending flag, the fence and the mask (C3 to C5 against G1): the core stores the flag, fences, loads the mask, and the guest stores the mask, fences, loads the flag, so that one of them sees the other. | x86_64 allows a read to pass an older write to a different location (§11.2.2, read here), so the fence is needed there; riscv64 and aarch64 need a full fence by the rules above. *Unverified here.* | Not modelled at all (a.4): the notify model has neither the flag nor the mask. |
| W5 | A failed compare-and-swap run happens only after a store to the word on x86_64, and also with no store on aarch64 without FEAT_LSE (the exclusives monitor cleared, `arm-arm` §B2.12.5, as note G.3 item 3 quotes it; not re-read). The model treats every failure as a guest store between the load and the swap. | The cited passage; *unverified here*. *Reasoning:* a failure with no store changes nothing in the word, so it is a run that retried without the guest storing; with *N* attempts that is at most as bad as *N* guest stores, which `GuestOr` supplies, but only up to the number of `GuestOr` calls a program contains. | `GuestOr` is the only cause of a failed attempt. |
| W6 | The reclamation point (b), a free that waits for every core to pass a quiescent point, is safe on hardware because a core's leaving its call is published with release and the free's load of the counter is acquire. | The same acquire and release rules. *Unverified here.* No rule for this counter was found in the sources read; the mechanism is M3's (ADR 0007 item 11). | The quiescent set is a model variable that every step sees at once. |
| W7 | The model's per-core steps are atomic with respect to each other, in particular a derive's check and add. On hardware a core's reads of the table that are not under a lock (B1's walk of the source and ancestors, I.6) can see a half-written update. | No rule found in the sources read. That a lock-free read of a slot's link fields is not torn is an assumption the structure must establish. *Unverified here.* | One atomic check step (a.4). |

## a.7 Multicore structure C is not modelled

Structure C, a kernel per core that owns its capabilities and talks to the others by messages, is left out. The reasons:

- It is a different state machine. A and B are one set of tables with a serialisation; C is per-core tables, an owner for each capability, and an ordering of messages ("each capability has an owning core ... The owner is then used as the synchronization point when necessary for all operations on these capabilities", Nevill, *An Evaluation of Capabilities for a Multikernel* (ETH Zurich master's thesis, 2012), §2.1). The properties Q1 to Q7 would have to be restated over message delivery, which the spike has no notion of.
- ADR 0007 keeps it open: "The three multicore structures of *Multicore structure* stay open" (ADR 0007, item 11).  I.6's table compares A, B and C by argument only.
- What the sources say about C, none of it checked here: Nevill's Figure 2.3 shows a copy ordered between two steps of a revoke even with individual acknowledgements, "leaving a capability in the system that should have been deleted by the revoke operation" (§2.1, read here); §3.1 gives delete as the operation that can change a retype check ("deleting the last copy of a descendant may affect the outcome of the retype check", resolved by marking the descendant *in-delete*), and Figure 3.1 a revoke and a retype across three cores; §2.4 requires that "once a revoke has been successfully initiated, that revoke must continue to completion". These are the same two hazards as Q2 and Q4 for A and B: an add between a mark and a sweep, and a revoke that a stream of derives delays. Whether a solution for A or B carries over to C is *reasoning* only.
- The results of A and B say nothing about message ordering, queue length or the interaction of an owner's retry with Q4's second clause. Part b records what the results do say about whether C is worth a later check.

## a.8 Where the results are

Part b of this note records, for each property and structure, the verdict the runs gave, with the log entry and commit of each, and part c the structure the evidence supports. Neither exists yet. This part (a) states the properties, the model and the bounds the verdicts are to be read against, and says nothing about whether a property holds.

## a.9 Sources

- ADR 0007 (`docs/adr/0007-exokernel-interface.md`), Decisions items 4, 5, 7, 9, 11 and Consequences; note `exokernel-interface/` C.3, E.3 to E.5, G.3, I.2, I.6 (read here).
- `reference/text/intel-sdm.txt` (325462-093) Vol. 3A §11.2.2; `reference/text/riscv-isa-manual.txt` (20261127) Vol. I §3.1, §3.1.1.3; `reference/text/arm-arm.txt` §B2.3 (introduction only; issue letter not confirmed in `reference/manifest.toml`).
- Nevill, *An Evaluation of Capabilities for a Multikernel*, ETH Zurich Systems Group master's thesis no. 46, May 2012, <https://barrelfish.org/publications/nevill-master-capabilities.pdf>: §2.1, Figure 2.3, §2.4, §3.1 read as extracted text on 2026-12-21. (The thesis's title is as printed on its title page.)
- Blackham, Shi, Heiser, *Improving interrupt response time in a verifiable protected microkernel*, EuroSys 2012, full text from <https://trustworthy.systems/publications/nictaabstracts/Blackham_SH_12.abstract>: the quoted sentence "simply re-executing the original system call will continue the operation" and "Forward progress is ensured by deactivating the endpoint at the beginning of delete operations" (§3.3) were found in the recovered text of a PDF whose cross-reference table was damaged; the section number of the first is not confirmed independently, since the two-column extraction interleaves headings.
- `spikes/interleavings/src/`: `model.rs`, `program.rs`, `locks.rs`, `steps.rs`, `notify.rs`, `invariants.rs`, `explore.rs`, `progress.rs`, `variants.rs`, read in full or in the parts the bullets of a.3 describe.
