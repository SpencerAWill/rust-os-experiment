# c. The choice

Status: Reference: not a decision (2026-12-22). Part of [the interleavings note](README.md); the decision is [ADR 0012](../../adr/0012-capability-table-serialisation.md). The decision is an ADR's; this part says what the evidence supports.

## c.1 The rule, and what it gives

The rule the structure is chosen by: if more than one structure passes every property with its reclamation variant, take the first that passes in the order A, B2, B1, B3 (least code first), with reclamation point *quiescent* (a core frees an object only after every core has passed a quiescent point), or the first alternative shown safe if that fails; the cost is stated in lock acquisitions per call, counted, not timed. Passing means: every property held within the bounds of [b.1](b-results.md#b1-the-runs), on the rows for that structure, read under the fairness reading named in c.2.

- **A passes** every cell of its two two-core rows: Q1 to Q7, Q4 under both readings, both reclamation points ([b.3.3](b-results.md#b33-by-structure-as-a-reading-aid-the-table-above-is-the-evidence); the rerun of b.1 on `01ecee1` plus the Q3 fix). On three cores Q1 and Q2 held and Q4 has **no verdict** (cut at the state cap, b.5); "passes every property" in this note does not cover three-core Q4. A's Q4 pass under Weak is by the model's construction (c.2). It is first in the order.
- **The result is A, with reclamation point *quiescent*, as the evidence stands.** Within these bounds nothing refutes A, and nothing is passed over to reach it. This is a choice by the rule, not a finding that A is best: the rule prefers the least code, and the model measures no cost of A in contention or time (c.3).
- **The runner-up is B2.** Its rows hold every property except Q4: it fails under Weak in all four rows and under Eventually as well in its two try rows; its blocking rows pass under Eventually (b.3.3), a *held* that is not exhaustive (b.5). It matters because it is the structure that keeps tables in separate trees from waiting on one another, so a core call on one tree need not wait for a call on another; if A's contention proves unacceptable the evidence says the next step is B2 with a fair lock, which was not modelled (*reasoning*). B1 fails Q6 and is out as modelled (X1). B3 fails Q7 as modelled, which is a gap of the model and not a verdict on B3 with an enforced order (X2); B3 is last in the rule's order, so the gap does not change the choice.
- **Reclamation (b), quiescent.** Both reclamation points held on every structure, so the matrix does not choose between them ([b.2](b-results.md#b2-the-structure-and-reclamation-point-do-not-separate-on-q1-and-q2)); the rule's default (b) stands, and the ADR's own item 11 asks for it. In A the two points coincide in the model (one lock covers every step, a.3), so for A the model has no evidence either way; the quiescent point is an obligation on the implementation that the model cannot test.

## c.2 The fairness reading the choice rests on

The sentence the properties were written from says "under weak fairness (every core with an enabled step eventually takes one)". Its name, weak, and its gloss, which is textbook strong fairness, disagree (a.3). The note ran both: **Weak**, the name (a core enabled in every state of a cycle steps in it) and **Eventually**, the gloss (a core enabled in some state steps in it). Eventually is a refinement of Weak: every Eventually violation is a Weak violation. So Eventually is not the sentence's own reading: under the fairness the sentence names, Weak, every B row fails Q4, and B2's blocking rows pass only under the stronger reading Eventually, whose *held* is also not exhaustive (b.5).

A passes Q4 under both readings, so the choice of A does not depend on which reading is right. B2's pass depends on it: under Weak every B2 row fails, so B2 passes only if its lock is a fair (queue) lock, which the model does not model and the runs do not show. That is a statement about the runner-up and what would be needed, not a result.

One point goes the other way and the choice must not hide it. A's pass under *Weak* is by construction: structure A's call is one atomic step in the model, so no state has a core waiting for A's lock ([b.4](b-results.md#b4-the-counterexamples), "A passes both"). The Weak failure that every B row shows, a waiting core starved between a looping core's calls, is possible in real code with an unfair lock on A too (*reasoning*). So the evidence supports A only **if the lock is fair**, and it does not test that: the fair lock is an **obligation** on the implementation that the model did not check, not a result the model shows. The requirement is the one place the results ask more of the interface than ADR 0007 states (c.5).

## c.3 What the choice costs: lock acquisitions per call

From the small run of [b.6](b-results.md#b6-locks-per-call) (measured here: 2 cores, 6 calls, programs of at most two, 3,528 program sets): **A 1.00, B1 1.26, B2 1.28, B3 3.77** lock acquisitions per call. The count is in the model's own accounting (a step takes at once every lock it needs and has not taken) and the full runs' attachments carry none. It does not say what contention costs: the model counts acquisitions and has no time, no cache cost and no number of cores beyond three, so **the cost of A's one lock under load is untested**. A takes one lock for every capability call from every core, the other structures take locks that let calls on separate tables or trees proceed together; how much that matters depends on how often cores call at once, which M3 can measure and the model cannot.

## c.4 Against S1 to S4

All *reasoning* from the structure and the results; the model measures none of these goals.

- **S1, kernel lab (two guests, one misbehaving).** A guest that calls a lot, or crashes inside a call, cannot be told apart in the model; A's calls are bounded (a revoke call does at most *B* units, and a destroy is stepped), so the lock is held for a bounded count of units per call. How long a core holds it is a time, not in the model. Neutral on the evidence.
- **S2, record and replay.** A's order of calls across cores is one total order by the lock, which a recorder in the core can log; B structures give a partial order. *Reasoning only*; no property tests it.
- **S3, fast server (several CPU cores, little core involvement).** The data path (events, polling, queues) does not use the capability table's lock (the interface keeps it off shared core state, as note I.8 argues); the table calls are the control path. A's one lock is the structure most exposed if S3 drives table calls at a high rate from many cores, and it is the cost c.3 says is untested.
- **S4, untrusted tenants (need no cooperation).** Two properties matter: a tenant cannot make another's revoke take more calls than ⌈*D*/*B*⌉ (Q4 clause 1, held on A), and a tenant cannot starve another's call by holding or retaking the lock (Q4 under Weak; held on A only by the model's construction, c.2). A hostile tenant that loops derives against a revoker is exactly the model's endless stream. With a fair lock, A meets S4 within the bounds; with an unfair one, the evidence does not show it. A try-lock revoke fails Q4 under Eventually on each structure that has a try mode (B1, B2, B3; A has none), so the evidence rules a try lock out for revoke.

## c.5 What ADR 0007 must change, and what it need not

The items are as numbered in [ADR 0007](../../adr/0007-exokernel-interface.md)'s list of decisions (read here). Only a counterexample or a gap that bears on the chosen structure is a reason to change an item.

**Items that need a change.**

- **Item 11, cores:** "The three multicore structures ... stay open." The evidence supports one; the item is to say structure A, reclamation point quiescent, as chosen by the rule above. This is a settling of an open point (the rule of c.1 chose it), not a repair of a counterexample.
- **Item 7, revocation:** it says "the lock structure is M3's" and that a re-issued revoke "completes within ⌈*N*/*B*⌉ steps that make progress". With structure A every call makes progress (A holds Q4 clause 1, within the bounds), and the lock-structure sentence is settled by item 11's change. What it must add is **that the table lock is starvation-free, for example a FIFO queue lock**: without it the progress sentence fails under textbook weak fairness, the fairness the sentence names, on every B structure the model has (b.4), and with a try-lock revoke it fails under both readings. A's own pass is by the model's construction (A has no waiting), so the requirement is an **obligation for the implementation that the model did not test**, not a result the model shows, and not a change to a counterexample. The counts item 7 uses call the descendants *N*; the note's *D* is the same number, so no change is needed for that, only awareness (the README's conventions).

**Items that need no change from this evidence.**

- **Item 4** (a flat table, delete re-attaches children). X1 (Q6 on B1) is a fault of B1's lock choice, not of the rule: the derive's check and add must be atomic against a delete. Under A they are one step, so the rule holds within the bounds. If a later structure splits them, the structure must make them atomic against a delete of the source or an ancestor.
- **Item 5** (slot and generation). No property tested names it as failing; generation wrap-around was not reached, and not tested.
- **Item 7's refusal rule** (a derive below an unfinished revoke is refused, not swept). Not contradicted: the broken variant that sweeps instead of refusing was rejected on A (variant test `q4_a_swept_derive_with_a_stream_of_derives`, b.7), so the check can tell the two apart; the refusal held on the structures that passed.
- **Item 7's destroy mark and its "no add completes after the mark"** (Q2). Held on every row of both matrices, two and three cores, so no change; whether the mark's *serialisation* is that of one lock follows from the choice of A (the mark and every add are under the one lock).
- **Item 9's per-queue serialisation and unbind** (Q5). Held on every row after the model fix; the model's first counterexample on A was a model bug (b.1). No change. The statement that unbinding takes the per-queue serialisation is what the model's delivery assumes; it is also the property the fix to the model established.
- **Item 9's notify bound and the one-unread-record rule** (Q3). Held on every row at *N* and the ring in {1, 2}, two cores; three cores not run.
- **Item 11's reclamation** ("only after every core has passed a point at which it can hold a reference"). Not contradicted; its mechanism is the implementation's, and the model cannot check the quiescent point for A.

**Gaps that stay open, not counterexamples.** The ADR's rules that the model does not reach (a.4): a destroy's wait on stops (item 11's "runs no later unit until every stop has taken effect"; Q7's second form is unreachable); weak-memory orderings of item 9 (W1 to W7, *unverified here*); Q4 on three cores (cut, b.5); program length 3 (not covered).

## c.6 What would reopen the choice

- **A measured contention cost** that S3 or S4 cannot accept: the evidence then points to B2 with a fair lock, whose model passes everything but Weak (and needs the fair lock to be checked, which means modelling a fair lock first).
- **A three-core Q4 verdict** that fails on A (cut here; a larger state cap or a smaller program set is needed) or **a program length 3 run** that finds a counterexample on A.
- **A fair lock modelled** and a result that the Weak failures of the B rows go away, which would make B2's rows pass and so make the rule's order matter again (A is still first).
- **A feature the model leaves out** that holds A's lock for long: a destroy that waits for a stop under the lock, a batched call holding a table across many entries, or a page-table walk done under it (a.4); the model has none, and the rule's answer assumes calls are short.
- **B3 with an enforced lock order modelled**, if B3's cost (3.77 acquisitions per call) ever mattered less than its parallelism: the rule orders B3 last, so it would reopen only for a reason of cost, not of correctness.
- **Multicore structure C**, not modelled (a.7), if the reasons to want per-core ownership appear: this part does not compare it.

## c.7 Other kernels

Not compared. No source on another kernel's capability-table locking was read for this note, and an unsourced comparison would be a claim without a citation; the one source part a read on another system is Nevill's multikernel thesis, for the hazards it describes (a.7).

## c.8 Sources

- [b-results.md](b-results.md) and the attachments and commits it names, for every verdict, count and counterexample.
- [a-model.md](a-model.md), for the properties, the model's bounds and the unverified weak-memory claims.
- ADR 0007 (`docs/adr/0007-exokernel-interface.md`), Decisions items 4, 5, 7, 9, 11, read here; ADR 0003 for S1 to S4; note `exokernel-interface/` I.6 and I.8.
