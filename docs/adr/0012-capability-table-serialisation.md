# ADR 0012: Capability table serialisation and reclamation point for M3

Status: Accepted (2026-12-22), in [chunk 030](../chunks/030-adr-0007-interleavings/spec.md) ([#93](https://github.com/SpencerAWill/rust-os-experiment/issues/93)). Evidence: [interleavings/](../research/interleavings/README.md) ("the note" below, parts a to c) and the spike [`spikes/interleavings/`](../../spikes/interleavings/README.md). It settles the open point of [ADR 0007](0007-exokernel-interface.md) items 7 and 11 (the lock structure and the reclamation point); it replaces the two sentences quoted under "Replaces" and changes nothing else in ADR 0007.

## In plain words

The core serialises capability-table calls (derive, delete, revoke, destroy, map, set event queue) with **one lock over all tables**, and that lock is **fair**: a waiting call is served in arrival order. An object a call can still refer to is freed only after every core has passed a quiescent point. Parallel per-tree locking (the note's B2) is the fallback if the one lock proves too slow; it was not chosen because the rule prefers the least code and the model does not measure contention. This is a result within stated bounds, not a proof.

## Context

ADR 0007 left the multicore lock structure open ("the lock structure is M3's", "the three multicore structures ... stay open"). Chunk 030 modelled four structures (A one lock; B1 a lock per domain table; B2 a lock per derivation tree; B3 a lock per slot) under 2 and 3 cores, each with immediate and quiescent reclamation, blocking and try-lock modes, and checked seven properties (the note, [a-model](../research/interleavings/a-model.md)). The results are in [b-results](../research/interleavings/b-results.md) and the choice in [c-choice](../research/interleavings/c-choice.md).

## Decision

1. **Structure A.** One lock serialises every capability-table call. Chosen by the rule of the chunk's spec (the first structure that passes every property, in the order A, B2, B1, B3, least code first); A passed every property in both reclamation modes within the bounds, B2 passed all but Q4 under the textbook fairness reading, B1 failed Q6 (a derive landing under a parent another core is deleting; schedules `[0,1,0]` on two cores, `[1,2,1]` on three), and B3's Q7 deadlock is a gap of the model (it does not enforce the specification's fixed lock order), not a verdict on B3.
2. **The lock is fair.** Q4 (revoke progress) holds under the spec's wording ("eventually") on every blocking structure and under the textbook reading ("weak") only on A, and only because the model's A has no waiting. With an unfair lock the progress sentence of ADR 0007 item 7 is not shown; the implementation must use a queue lock or equivalent. A try-lock revoke fails Q4 on every structure that has the mode and is not used for revoke.
3. **Reclamation point (b), quiescent.** ADR 0007 item 11 already requires it ("only after every core has passed a point at which it can hold a reference"); both points held on every row, so the model does not separate them, and the quiescent point stays an obligation on the implementation the model cannot test.
4. **Fallback.** If measured contention on A is unacceptable for S3 or S4, the next step is B2 with a fair lock, which must first be modelled; the note's c.6 lists what reopens this choice.

## Replaces

These replace the quoted text of ADR 0007 and nothing else.

- **Item 7**, the sentence "the lock structure is M3's" is replaced by: "the table calls are serialised by one fair lock over all capability tables (ADR 0012), so the mark is set, and every add is made, under that lock". The progress clause "a re-issued revoke completes within ⌈*N*/*B*⌉ steps that make progress" gains: "a call waiting for the table lock is served in arrival order".
- **Item 11**, the last sentence "The three multicore structures of *Multicore structure* stay open." is replaced by: "The multicore structure is structure A of ADR 0012: one fair lock over all capability tables, with quiescent reclamation."

## Not changed

Items 4, 5 and 9 and item 7's refusal and destroy-mark rules were not contradicted within the bounds (the note, c.5). Not shown: weak-memory orderings (W1 to W7, unverified here), a destroy's wait on a stop, program length 3, and Q4 on three cores (cut at the state cap, no verdict), and the contention cost of one lock (the model counts acquisitions, not time).

## Consequences

- M3's table code takes one lock and holds it for a bounded count of units per call; calls on separate trees do not run in parallel. Cost counted in the small run: A 1.00 acquisition per call, B2 1.28 (note b.6).
- The first M3 chunk must give the lock fairness and test it; a fairness regression is a bug against this ADR.
- A measured contention problem reopens the choice with B2 as the candidate.
