# b. The results

Status: Reference: not a decision (2026-12-22). Part of [the interleavings note](README.md); the decision is [ADR 0012](../../adr/0012-capability-table-serialisation.md).

Every verdict here means **held within these bounds**, never proved: the model enumerates the schedules of programs of at most two calls (Q4's stream core runs a program of three calls, [derive, delete, derive], see b.1), and says nothing about longer programs, other sizes or the interface features [a.4](a-model.md#a4-what-the-spike-does-not-model) lists. A counterexample is a schedule the model reached and is exact for the model; whether it shows a flaw of the structure or of the model is said for each in b.4. A *held* for Q4 under the fairness reading called Eventually is weaker still: the cycle search does not look for a fair sub-cycle inside a component that is not fair as a whole, so that *held* is not exhaustive (b.5).

## b.1 The runs

| Run | Evidence | Commit |
|---|---|---|
| Two cores | [`run-two-cores.txt`](../../chunks/030-adr-0007-interleavings/attachments/run-two-cores.txt) | all 14 rows rerun on `01ecee1` plus the change committed afterwards as `c26fd84` (the attachment's header: the Q3 ledger fix and `unsafe_code` denied in the stub); the matrix before that rerun ran B rows at `e9d0d34` and A rows at `4fa14c3` |
| Three cores | [`run-three-cores.txt`](../../chunks/030-adr-0007-interleavings/attachments/run-three-cores.txt) | `8a64eb1` (code as `4fa14c3`), before both `01ecee1` and the Q3 fix; not repeated |

The two-core rerun gave the same verdict on every cell and the same counterexample schedules as the earlier matrix (compared here by `diff` of the attachment's `MATRIX` lines at `8a64eb1` and now, after removing the schedule text from the lines and sorting; the rows differ only in order and in the "(2 cores)" label). The three-core run does not include Q3 (`full_three_cores` runs Q1, Q2 and, through `q4_row`, Q4, `full.rs`, read here), so the Q3 fix does not touch it; the refactor `01ecee1` and the later Q3 change were not re-checked on three cores, where Q1 and Q2 held at `8a64eb1` and Q4 was cut.

**Two cores, what was run** (the attachment's header lines, and the entry points in `spikes/interleavings/src/full.rs`, read here). Every property Q1 to Q7 on every row, at program length 2 (at most two calls per core), *B*, *N* and the ring each in {1, 2}. The runs started from the initial states `chain`, `fan` and `mixed` (`full.rs`, `inits()`; `base` is not among them) and used an 18-call pool: the 12 table calls plus two notifies, consume and three guest steps (`Pool::run` in `program.rs`, read here). Which properties were checked from which of the three initial states is in the run's source, not in the attachment, and I did not trace it. Q4 ran from the same three initial states with *N* = 2 and a ring of 2, a revoke of slot 2 against one stream core, *B* in {1, 2} (`full.rs`, `q4_row`). The stream is of two kinds: a finite one, the program [derive 2 into 5, delete 5, derive 2 into 5], three calls (`derive_stream` in `progress.rs`, read here; the second program it generates, into slot 9, is used only with three cores), and an endless one (derive then delete into slot 5, looped). No run was cut or killed (the attachment has no `CUT` line); the largest memory growth was 471 MiB and the longest row 150 s (attachment, "row summaries"). The bounds reduced from the design first set are the program length (3 to 2) and, for three cores, *B* (to 1); they are in b.5. The cost that forced the reduction was measured by a stride sample of one combination (B1, *N* = 2, ring 2): length 3 on two cores about 7 to 10 hours per combination per row, length 2 about 20 to 30 seconds. The sample's output is not attached: those figures are recorded in the chunk's work log (entry of 2026-12-22T00:19Z, the sampled cost), output not attached, and I could not check them here.

**The A rows were first run with a model bug.** The first A run gave a Q5 counterexample, `init 2 core0=[Revoke { x: 2, budget: 1 }] core1=[Notify { bits: 1 }]`, `OrphanRecord`, schedule `[1, 0, 1, 1, 1, 1]` (the attachment as committed at `8a64eb1`, section "first A run (superseded, model bug)"; the rerun attachment no longer holds that section). It was a fault in the model, not in structure A: A's revoke was one atomic step, so the rule that an unbind waits for a delivery's queue lock never applied to it. Commit `4fa14c3` made A's revoke wait for the lock (its diff is to `steps.rs`: `unbind_waits` now treats a revoke in A as an unbinding call, read here). The whole two-core matrix, B rows included, was then rerun after the later fixes (b.1 table), and the table in b.3.1 is from that rerun.

**Three cores, what was run.** Q1, Q2 and Q4 only, at program length 2, *B* = 1, *N* = 1, ring 1, state cap 3,000,000, on the 14 rows, from the same three initial states (attachment header; the count of program sets is not in the attachment). Q4 ran with two stream cores and was **cut at the state cap in every row and under both readings**: it gave **no verdict** (b.5). The peak memory growth was 3,916 MiB and the longest row 2,944 s (attachment, "row summaries").

**Reading the matrix.** A row is a structure, a reclamation point (*immediate*: free at the destroy's last unit; *quiescent*: free after every core has passed a point outside a call) and a lock mode (*blocking*: a step whose locks another core holds waits; *try*: it gives up and retries). Structure A has one lock and no try mode (a.3), so it has two rows and each B structure four: 14 rows. Q4 is judged under two fairness readings, [a.3](a-model.md#a3-the-model-what-the-spike-implements) "Progress": **Weak**, the textbook weak fairness (a core enabled in every state of the cycle steps within it), and **Eventually** (a core enabled in some state of the cycle steps within it, which is textbook strong fairness). The sentence the properties were written from says "under weak fairness (every core with an enabled step eventually takes one)": its name is Weak and its gloss is Eventually, and the two disagree. Eventually is a refinement of Weak: the set of cores enabled in every state of a cycle is a subset of those enabled in some state (`Scc::fair`, `progress.rs`), so every violation found under Eventually is also one under Weak. Under the fairness the sentence names, Weak, every B row fails Q4 (b.3.3); the same lock gives different verdicts under the two readings (b.4).

## b.2 The structure and reclamation point do not separate on Q1 and Q2

A row that reads *held* for Q1 and Q2 under *immediate* is not evidence for freeing a domain object immediately. In the table calls every access to a table is under its lock, so the free cannot be seen to come early; the two reclamation points are separated only by an access outside the locks, which the model has only as the lookup call `Peek` and in the broken variant `FreeEarly` (commits `fb4321d`, which added the lock structures, and `e9d9b9c`). The `FreeEarly` variant was rejected on B1, B2 and B3 under quiescent options (the check can fail on a free before the quiescent point; the test `q1_free_before_the_quiescent_point`, in `small-run-lib-tests.txt`); in A both reclamation points coincide, because one lock covers every step (`a.3`, structure A). The two-core matrix has the same Q1 and Q2 verdicts for both points on every structure. So the matrix says no reclamation point is refuted within the bounds, and says nothing for choosing between them; the reason to prefer *quiescent* is ADR 0007's own item 11, which requires that a core frees an object only after every core has passed a point at which it can hold a reference.

## b.3 The verdicts

One row per cell. The first column is the row's key: `V2` two cores, `V3` three cores, then structure, reclamation point (`imm`, `qui`), lock mode (`blo`, `try`) and property. The Q4 cells name the reading. The last column names the counterexample of b.4 or the reason of b.5. Every two-core cell is from the attachment `run-two-cores.txt` (the lines `MATRIX <structure>,<reclamation>,<lock mode>`), from the rerun of b.1 (commit `01ecee1` plus the change later committed as `c26fd84`). Every three-core cell is from `run-three-cores.txt`, commit `8a64eb1`. *Held*: held within the bounds of b.1. *COUNTEREXAMPLE*: a schedule is in b.4. *VIOLATED*: a cycle the fair-cycle search found (b.4). *CUT*: no verdict.

### b.3.1 Two cores: 14 rows, Q1 to Q7 (Q4 twice)

| Key | Structure | Reclamation | Lock mode | Property | Verdict | Where |
|---|---|---|---|---|---|---|
| V2-a-imm-blo-Q1 | A | immediate | blocking | Q1 | held |  |
| V2-a-imm-blo-Q2 | A | immediate | blocking | Q2 | held |  |
| V2-a-imm-blo-Q3 | A | immediate | blocking | Q3 | held |  |
| V2-a-imm-blo-Q4Eventually | A | immediate | blocking | Q4 Eventually | held |  |
| V2-a-imm-blo-Q4Weak | A | immediate | blocking | Q4 Weak | held |  |
| V2-a-imm-blo-Q5 | A | immediate | blocking | Q5 | held |  |
| V2-a-imm-blo-Q6 | A | immediate | blocking | Q6 | held |  |
| V2-a-imm-blo-Q7 | A | immediate | blocking | Q7 | held |  |
| V2-a-qui-blo-Q1 | A | quiescent | blocking | Q1 | held |  |
| V2-a-qui-blo-Q2 | A | quiescent | blocking | Q2 | held |  |
| V2-a-qui-blo-Q3 | A | quiescent | blocking | Q3 | held |  |
| V2-a-qui-blo-Q4Eventually | A | quiescent | blocking | Q4 Eventually | held |  |
| V2-a-qui-blo-Q4Weak | A | quiescent | blocking | Q4 Weak | held |  |
| V2-a-qui-blo-Q5 | A | quiescent | blocking | Q5 | held |  |
| V2-a-qui-blo-Q6 | A | quiescent | blocking | Q6 | held |  |
| V2-a-qui-blo-Q7 | A | quiescent | blocking | Q7 | held |  |
| V2-b1-imm-blo-Q1 | B1 | immediate | blocking | Q1 | held |  |
| V2-b1-imm-blo-Q2 | B1 | immediate | blocking | Q2 | held |  |
| V2-b1-imm-blo-Q3 | B1 | immediate | blocking | Q3 | held |  |
| V2-b1-imm-blo-Q4Eventually | B1 | immediate | blocking | Q4 Eventually | held |  |
| V2-b1-imm-blo-Q4Weak | B1 | immediate | blocking | Q4 Weak | VIOLATED | see b.4 |
| V2-b1-imm-blo-Q5 | B1 | immediate | blocking | Q5 | held |  |
| V2-b1-imm-blo-Q6 | B1 | immediate | blocking | Q6 | COUNTEREXAMPLE | X1 |
| V2-b1-imm-blo-Q7 | B1 | immediate | blocking | Q7 | held |  |
| V2-b1-imm-try-Q1 | B1 | immediate | try | Q1 | held |  |
| V2-b1-imm-try-Q2 | B1 | immediate | try | Q2 | held |  |
| V2-b1-imm-try-Q3 | B1 | immediate | try | Q3 | held |  |
| V2-b1-imm-try-Q4Eventually | B1 | immediate | try | Q4 Eventually | VIOLATED | see b.4 |
| V2-b1-imm-try-Q4Weak | B1 | immediate | try | Q4 Weak | VIOLATED | see b.4 |
| V2-b1-imm-try-Q5 | B1 | immediate | try | Q5 | held |  |
| V2-b1-imm-try-Q6 | B1 | immediate | try | Q6 | COUNTEREXAMPLE | X1 |
| V2-b1-imm-try-Q7 | B1 | immediate | try | Q7 | held |  |
| V2-b1-qui-blo-Q1 | B1 | quiescent | blocking | Q1 | held |  |
| V2-b1-qui-blo-Q2 | B1 | quiescent | blocking | Q2 | held |  |
| V2-b1-qui-blo-Q3 | B1 | quiescent | blocking | Q3 | held |  |
| V2-b1-qui-blo-Q4Eventually | B1 | quiescent | blocking | Q4 Eventually | held |  |
| V2-b1-qui-blo-Q4Weak | B1 | quiescent | blocking | Q4 Weak | VIOLATED | see b.4 |
| V2-b1-qui-blo-Q5 | B1 | quiescent | blocking | Q5 | held |  |
| V2-b1-qui-blo-Q6 | B1 | quiescent | blocking | Q6 | COUNTEREXAMPLE | X1 |
| V2-b1-qui-blo-Q7 | B1 | quiescent | blocking | Q7 | held |  |
| V2-b1-qui-try-Q1 | B1 | quiescent | try | Q1 | held |  |
| V2-b1-qui-try-Q2 | B1 | quiescent | try | Q2 | held |  |
| V2-b1-qui-try-Q3 | B1 | quiescent | try | Q3 | held |  |
| V2-b1-qui-try-Q4Eventually | B1 | quiescent | try | Q4 Eventually | VIOLATED | see b.4 |
| V2-b1-qui-try-Q4Weak | B1 | quiescent | try | Q4 Weak | VIOLATED | see b.4 |
| V2-b1-qui-try-Q5 | B1 | quiescent | try | Q5 | held |  |
| V2-b1-qui-try-Q6 | B1 | quiescent | try | Q6 | COUNTEREXAMPLE | X1 |
| V2-b1-qui-try-Q7 | B1 | quiescent | try | Q7 | held |  |
| V2-b2-imm-blo-Q1 | B2 | immediate | blocking | Q1 | held |  |
| V2-b2-imm-blo-Q2 | B2 | immediate | blocking | Q2 | held |  |
| V2-b2-imm-blo-Q3 | B2 | immediate | blocking | Q3 | held |  |
| V2-b2-imm-blo-Q4Eventually | B2 | immediate | blocking | Q4 Eventually | held |  |
| V2-b2-imm-blo-Q4Weak | B2 | immediate | blocking | Q4 Weak | VIOLATED | see b.4 |
| V2-b2-imm-blo-Q5 | B2 | immediate | blocking | Q5 | held |  |
| V2-b2-imm-blo-Q6 | B2 | immediate | blocking | Q6 | held |  |
| V2-b2-imm-blo-Q7 | B2 | immediate | blocking | Q7 | held |  |
| V2-b2-imm-try-Q1 | B2 | immediate | try | Q1 | held |  |
| V2-b2-imm-try-Q2 | B2 | immediate | try | Q2 | held |  |
| V2-b2-imm-try-Q3 | B2 | immediate | try | Q3 | held |  |
| V2-b2-imm-try-Q4Eventually | B2 | immediate | try | Q4 Eventually | VIOLATED | see b.4 |
| V2-b2-imm-try-Q4Weak | B2 | immediate | try | Q4 Weak | VIOLATED | see b.4 |
| V2-b2-imm-try-Q5 | B2 | immediate | try | Q5 | held |  |
| V2-b2-imm-try-Q6 | B2 | immediate | try | Q6 | held |  |
| V2-b2-imm-try-Q7 | B2 | immediate | try | Q7 | held |  |
| V2-b2-qui-blo-Q1 | B2 | quiescent | blocking | Q1 | held |  |
| V2-b2-qui-blo-Q2 | B2 | quiescent | blocking | Q2 | held |  |
| V2-b2-qui-blo-Q3 | B2 | quiescent | blocking | Q3 | held |  |
| V2-b2-qui-blo-Q4Eventually | B2 | quiescent | blocking | Q4 Eventually | held |  |
| V2-b2-qui-blo-Q4Weak | B2 | quiescent | blocking | Q4 Weak | VIOLATED | see b.4 |
| V2-b2-qui-blo-Q5 | B2 | quiescent | blocking | Q5 | held |  |
| V2-b2-qui-blo-Q6 | B2 | quiescent | blocking | Q6 | held |  |
| V2-b2-qui-blo-Q7 | B2 | quiescent | blocking | Q7 | held |  |
| V2-b2-qui-try-Q1 | B2 | quiescent | try | Q1 | held |  |
| V2-b2-qui-try-Q2 | B2 | quiescent | try | Q2 | held |  |
| V2-b2-qui-try-Q3 | B2 | quiescent | try | Q3 | held |  |
| V2-b2-qui-try-Q4Eventually | B2 | quiescent | try | Q4 Eventually | VIOLATED | see b.4 |
| V2-b2-qui-try-Q4Weak | B2 | quiescent | try | Q4 Weak | VIOLATED | see b.4 |
| V2-b2-qui-try-Q5 | B2 | quiescent | try | Q5 | held |  |
| V2-b2-qui-try-Q6 | B2 | quiescent | try | Q6 | held |  |
| V2-b2-qui-try-Q7 | B2 | quiescent | try | Q7 | held |  |
| V2-b3-imm-blo-Q1 | B3 | immediate | blocking | Q1 | held |  |
| V2-b3-imm-blo-Q2 | B3 | immediate | blocking | Q2 | held |  |
| V2-b3-imm-blo-Q3 | B3 | immediate | blocking | Q3 | held |  |
| V2-b3-imm-blo-Q4Eventually | B3 | immediate | blocking | Q4 Eventually | held |  |
| V2-b3-imm-blo-Q4Weak | B3 | immediate | blocking | Q4 Weak | VIOLATED | see b.4 |
| V2-b3-imm-blo-Q5 | B3 | immediate | blocking | Q5 | held |  |
| V2-b3-imm-blo-Q6 | B3 | immediate | blocking | Q6 | held |  |
| V2-b3-imm-blo-Q7 | B3 | immediate | blocking | Q7 | COUNTEREXAMPLE | X2 |
| V2-b3-imm-try-Q1 | B3 | immediate | try | Q1 | held |  |
| V2-b3-imm-try-Q2 | B3 | immediate | try | Q2 | held |  |
| V2-b3-imm-try-Q3 | B3 | immediate | try | Q3 | held |  |
| V2-b3-imm-try-Q4Eventually | B3 | immediate | try | Q4 Eventually | VIOLATED | see b.4 |
| V2-b3-imm-try-Q4Weak | B3 | immediate | try | Q4 Weak | VIOLATED | see b.4 |
| V2-b3-imm-try-Q5 | B3 | immediate | try | Q5 | held |  |
| V2-b3-imm-try-Q6 | B3 | immediate | try | Q6 | held |  |
| V2-b3-imm-try-Q7 | B3 | immediate | try | Q7 | held |  |
| V2-b3-qui-blo-Q1 | B3 | quiescent | blocking | Q1 | held |  |
| V2-b3-qui-blo-Q2 | B3 | quiescent | blocking | Q2 | held |  |
| V2-b3-qui-blo-Q3 | B3 | quiescent | blocking | Q3 | held |  |
| V2-b3-qui-blo-Q4Eventually | B3 | quiescent | blocking | Q4 Eventually | held |  |
| V2-b3-qui-blo-Q4Weak | B3 | quiescent | blocking | Q4 Weak | VIOLATED | see b.4 |
| V2-b3-qui-blo-Q5 | B3 | quiescent | blocking | Q5 | held |  |
| V2-b3-qui-blo-Q6 | B3 | quiescent | blocking | Q6 | held |  |
| V2-b3-qui-blo-Q7 | B3 | quiescent | blocking | Q7 | COUNTEREXAMPLE | X2 |
| V2-b3-qui-try-Q1 | B3 | quiescent | try | Q1 | held |  |
| V2-b3-qui-try-Q2 | B3 | quiescent | try | Q2 | held |  |
| V2-b3-qui-try-Q3 | B3 | quiescent | try | Q3 | held |  |
| V2-b3-qui-try-Q4Eventually | B3 | quiescent | try | Q4 Eventually | VIOLATED | see b.4 |
| V2-b3-qui-try-Q4Weak | B3 | quiescent | try | Q4 Weak | VIOLATED | see b.4 |
| V2-b3-qui-try-Q5 | B3 | quiescent | try | Q5 | held |  |
| V2-b3-qui-try-Q6 | B3 | quiescent | try | Q6 | held |  |
| V2-b3-qui-try-Q7 | B3 | quiescent | try | Q7 | held |  |

### b.3.2 Three cores: 14 rows, Q1, Q2 and Q4 (Q4 twice)

| Key | Structure | Reclamation | Lock mode | Property | Verdict | Where |
|---|---|---|---|---|---|---|
| V3-a-imm-blo-Q1 | A | immediate | blocking | Q1 | held |  |
| V3-a-imm-blo-Q2 | A | immediate | blocking | Q2 | held |  |
| V3-a-imm-blo-Q4Eventually | A | immediate | blocking | Q4 Eventually | CUT | b.5 |
| V3-a-imm-blo-Q4Weak | A | immediate | blocking | Q4 Weak | CUT | b.5 |
| V3-a-qui-blo-Q1 | A | quiescent | blocking | Q1 | held |  |
| V3-a-qui-blo-Q2 | A | quiescent | blocking | Q2 | held |  |
| V3-a-qui-blo-Q4Eventually | A | quiescent | blocking | Q4 Eventually | CUT | b.5 |
| V3-a-qui-blo-Q4Weak | A | quiescent | blocking | Q4 Weak | CUT | b.5 |
| V3-b1-imm-blo-Q1 | B1 | immediate | blocking | Q1 | held |  |
| V3-b1-imm-blo-Q2 | B1 | immediate | blocking | Q2 | held |  |
| V3-b1-imm-blo-Q4Eventually | B1 | immediate | blocking | Q4 Eventually | CUT | b.5 |
| V3-b1-imm-blo-Q4Weak | B1 | immediate | blocking | Q4 Weak | CUT | b.5 |
| V3-b1-imm-try-Q1 | B1 | immediate | try | Q1 | held |  |
| V3-b1-imm-try-Q2 | B1 | immediate | try | Q2 | held |  |
| V3-b1-imm-try-Q4Eventually | B1 | immediate | try | Q4 Eventually | CUT | b.5 |
| V3-b1-imm-try-Q4Weak | B1 | immediate | try | Q4 Weak | CUT | b.5 |
| V3-b1-qui-blo-Q1 | B1 | quiescent | blocking | Q1 | held |  |
| V3-b1-qui-blo-Q2 | B1 | quiescent | blocking | Q2 | held |  |
| V3-b1-qui-blo-Q4Eventually | B1 | quiescent | blocking | Q4 Eventually | CUT | b.5 |
| V3-b1-qui-blo-Q4Weak | B1 | quiescent | blocking | Q4 Weak | CUT | b.5 |
| V3-b1-qui-try-Q1 | B1 | quiescent | try | Q1 | held |  |
| V3-b1-qui-try-Q2 | B1 | quiescent | try | Q2 | held |  |
| V3-b1-qui-try-Q4Eventually | B1 | quiescent | try | Q4 Eventually | CUT | b.5 |
| V3-b1-qui-try-Q4Weak | B1 | quiescent | try | Q4 Weak | CUT | b.5 |
| V3-b2-imm-blo-Q1 | B2 | immediate | blocking | Q1 | held |  |
| V3-b2-imm-blo-Q2 | B2 | immediate | blocking | Q2 | held |  |
| V3-b2-imm-blo-Q4Eventually | B2 | immediate | blocking | Q4 Eventually | CUT | b.5 |
| V3-b2-imm-blo-Q4Weak | B2 | immediate | blocking | Q4 Weak | CUT | b.5 |
| V3-b2-imm-try-Q1 | B2 | immediate | try | Q1 | held |  |
| V3-b2-imm-try-Q2 | B2 | immediate | try | Q2 | held |  |
| V3-b2-imm-try-Q4Eventually | B2 | immediate | try | Q4 Eventually | CUT | b.5 |
| V3-b2-imm-try-Q4Weak | B2 | immediate | try | Q4 Weak | CUT | b.5 |
| V3-b2-qui-blo-Q1 | B2 | quiescent | blocking | Q1 | held |  |
| V3-b2-qui-blo-Q2 | B2 | quiescent | blocking | Q2 | held |  |
| V3-b2-qui-blo-Q4Eventually | B2 | quiescent | blocking | Q4 Eventually | CUT | b.5 |
| V3-b2-qui-blo-Q4Weak | B2 | quiescent | blocking | Q4 Weak | CUT | b.5 |
| V3-b2-qui-try-Q1 | B2 | quiescent | try | Q1 | held |  |
| V3-b2-qui-try-Q2 | B2 | quiescent | try | Q2 | held |  |
| V3-b2-qui-try-Q4Eventually | B2 | quiescent | try | Q4 Eventually | CUT | b.5 |
| V3-b2-qui-try-Q4Weak | B2 | quiescent | try | Q4 Weak | CUT | b.5 |
| V3-b3-imm-blo-Q1 | B3 | immediate | blocking | Q1 | held |  |
| V3-b3-imm-blo-Q2 | B3 | immediate | blocking | Q2 | held |  |
| V3-b3-imm-blo-Q4Eventually | B3 | immediate | blocking | Q4 Eventually | CUT | b.5 |
| V3-b3-imm-blo-Q4Weak | B3 | immediate | blocking | Q4 Weak | CUT | b.5 |
| V3-b3-imm-try-Q1 | B3 | immediate | try | Q1 | held |  |
| V3-b3-imm-try-Q2 | B3 | immediate | try | Q2 | held |  |
| V3-b3-imm-try-Q4Eventually | B3 | immediate | try | Q4 Eventually | CUT | b.5 |
| V3-b3-imm-try-Q4Weak | B3 | immediate | try | Q4 Weak | CUT | b.5 |
| V3-b3-qui-blo-Q1 | B3 | quiescent | blocking | Q1 | held |  |
| V3-b3-qui-blo-Q2 | B3 | quiescent | blocking | Q2 | held |  |
| V3-b3-qui-blo-Q4Eventually | B3 | quiescent | blocking | Q4 Eventually | CUT | b.5 |
| V3-b3-qui-blo-Q4Weak | B3 | quiescent | blocking | Q4 Weak | CUT | b.5 |
| V3-b3-qui-try-Q1 | B3 | quiescent | try | Q1 | held |  |
| V3-b3-qui-try-Q2 | B3 | quiescent | try | Q2 | held |  |
| V3-b3-qui-try-Q4Eventually | B3 | quiescent | try | Q4 Eventually | CUT | b.5 |
| V3-b3-qui-try-Q4Weak | B3 | quiescent | try | Q4 Weak | CUT | b.5 |

**Row count.** The two-core matrix is 14 rows by 8 cells (Q1, Q2, Q3, Q4 under Eventually, Q4 under Weak, Q5, Q6, Q7) = 112 verdict rows; the three-core matrix is 14 rows by 4 cells (Q1, Q2, Q4 twice) = 56. The two grep counts that check it, run from this folder, are `grep -c '^| V2-' b-results.md` (112) and `grep -c '^| V3-' b-results.md` (56). The summary by outcome, from the same rows: two cores, 6 counterexamples (4 Q6 on B1, 2 Q7 on B3), 18 violated Q4 cells (12 under Weak on every B row, 6 under Eventually on every B try row), every other cell held; three cores, Q1 and Q2 held on 28 cells and Q4 cut on 28.

### b.3.3 By structure, as a reading aid (the table above is the evidence)

| | Q1 Q2 Q3 Q5 | Q6 | Q7 | Q4 Eventually | Q4 Weak |
|---|---|---|---|---|---|
| A (2 rows, blocking) | held | held | held | held | held |
| B1 (4 rows) | held | **fails**, all 4 rows | held | blocking held; try **violated** | **violated** |
| B2 (4 rows) | held | held | held | blocking held; try **violated** | **violated** |
| B3 (4 rows) | held | held | blocking **fails** (a modelling gap, b.4); try held | blocking held; try **violated** | **violated** |

Every B row fails Q4 under Weak, the fairness the properties' sentence names; every try-lock row also fails it under Eventually; A passes all, both readings included, but its Weak pass is by the model's construction (b.4); B2 passes every property except Q4: it fails Q4 under Weak in its blocking rows and under both readings in its try rows. Eventually *held* is not exhaustive (b.5). Reclamation point makes no difference to any cell.

## b.4 The counterexamples

The schedules are the attachment's, the explanations are from reading the model's source. In a schedule the numbers are the cores in the order they took steps.

**X1. Q6, B1, all four B1 rows, two cores.** `init 0 core0=[Derive { src: 2, dst: 9, rights: 6 }] core1=[Delete(2)]`, `BadLink`, schedule `[0, 1, 0]` (init 0 is `chain`: the order of `inits()` in `full.rs`, read here). Core 0's derive takes its check (slot 2 is live and not marked) then core 1 deletes slot 2, then core 0's add step adds a child whose parent link names the slot that was just deleted. Under B1 a derive takes only the destination table's lock (here the child's table, slot 9 is in it) and the delete takes the owner's table, so no lock is common to the two and the gap between a derive's check and its add is open (`locks::need` in `locks.rs`, read here: B1's derive takes only its destination's table lock). The same shape on three cores: `init 0 core0=[Derive { src: 2, dst: 5, rights: 15 }] core1=[Derive { src: 2, dst: 9, rights: 6 }] core2=[Delete(2)]`, `BadLink`, schedule `[1, 2, 1]`, reported once in the three-core attachment; the schedule has the shape of X1 and Q6 was not among that run's properties (`full_three_cores` runs Q1 and Q2, `full.rs`), so it is incidental. The attachment does not say in which three-core rows it appeared, and I attribute it to B1 from the shape of the schedule, not from a row label. This is what note I.6 argued ("one lock per table is not enough, since a derive's ancestor walk and a revoke cross tables"); it is now a reached schedule, not an argument. It is a verdict on B1 as modelled, not on a rule of ADR 0007: item 4's delete-and-re-attach is not shown wrong, only that a derive's check and add must be one atomic unit against the delete.

**X2. Q7, B3, blocking, both reclamation points, two cores.** `init 0 core0=[Revoke { x: 2, budget: 2 }] core1=[Revoke { x: 0, budget: 2 }]`, schedule `[0, 1, 1]`: a deadlock. As the run's report described it (not shown in the attachment, and not traced here), core 0's revoke of slot 2 holds the lock of slot 2 and wants slots 3 and 4, and core 1's revoke of slot 0 holds slots 0, 3 and 4 and wants slot 2. **This is a modelling gap, not a verdict on B3.** The model takes each of B3's locks when the step that needs it runs, in step order, and has no global lock order; B3 as intended is a lock per slot taken hand-over-hand along the walk in a fixed lock order (ADR 0007's note, I.6, leaves the order to M3), and a fixed order, enforced, is what the model lacks. The result is reported as it stands. It says that B3 without an enforced order can deadlock, which was always so (a lock order is the fix, and is why `OppositeOrder` is a broken variant); it does not say B3 with an enforced order deadlocks, and the model has no way to check the enforced order. Nothing here shows B3 safe or unsafe on Q7. The same Q7 cell is *held* in B3's two try rows (*reasoning*: a try step gives up what it holds, so it does not wait with locks held).

**X3. Q5, A, first run (superseded).** Described in b.1: a model bug, fixed at `4fa14c3`, not a result; the rerun attachment no longer holds the schedule.

**Q4, the violated cells.** The attachment records the verdict (`VIOLATED`) and no schedule or cycle for these. The mechanisms below come from reading how the cycle search and the lock steps work and from a smaller run at commit `6e52a36`, whose bounds differ from the matrix's and whose output is not attached; no printed schedule in the evidence shows them. A *held* for Q4 under Eventually is not exhaustive (b.5): the cycle search judges fairness once per whole component and does not look for a fair sub-cycle in a component that is not fair as a whole.

- *Weak, every B blocking row.* Under a blocking lock the revoker is not enabled in every state of the cycle: the lock is free only between the stream core's calls, so a revoker that is waiting can be starved while a looped derive and delete take the lock again and again. Textbook weak fairness does not force it to step. *Reasoning:* a fair (queue) lock would exclude it. The try rows fail Weak for the second reason below. The model has no fair lock (a.4, "A fair or unfair lock as a mechanism"), so this is a statement that *the structure as modelled needs a fair lock to pass under Weak*, not that a fair lock would pass; that is unmodelled.
- *Eventually, every try row (and so Weak too).* A revoker whose step is a try-lock retry can fail to take the lock on every attempt while the stream runs; the cycle is a fair one under both readings, so it is a violation of Q4's second clause: calls without progress cannot repeat without end. A blocking lock does not have this cycle under Eventually.
- *A passes both.* Reason: A's call is one atomic step, so the model has no state in which a core waits for A's lock (a.3). The Weak pass for A therefore holds **by construction of the model**, not because A's lock is fair: it is true of A's calls as atomic steps, and says nothing about how long a core waits for the one lock in real code. Under an unfair real lock the same starvation that the Weak violations show for B can occur in A (*reasoning*; the model does not show it).
- The smaller run at `6e52a36` also found a clause 1 failure on B1 (the count of revoke calls that delete a descendant exceeded ⌈*D*/*B*⌉, 4 against 3, with a derive stream of up to four in the other table; schedule `[2,0,0,0,0,0,2,0,0,0,0]`; not attached). The two-core matrix, with a stream of at most two derives, gives B1 *held* on Q4 under Eventually in blocking rows. These two do not contradict each other (different stream lengths), but the matrix does not reproduce the clause 1 failure and the note does not claim B1 passes clause 1 for longer streams.

## b.5 What the bounds leave out of these verdicts

- **Program length 3 is not covered by any run**, for any property (about 7 to 10 hours per combination and row on two cores, from the stride sample of b.1, recorded in the chunk's work log (entry of 2026-12-22T00:19Z, the sampled cost), output not attached). A property that needs three calls on one core, or a longer chain on one, was not checked. Q4's stream core runs a three-call program ([derive, delete, derive]); that is the one place a core ran three calls.
- **Three cores run Q1, Q2 and Q4 only, with *B* = 1, *N* = 1, a ring of 1, and the 12-call table pool `Pool::full`** (`full_three_cores` uses the pool with no notify side, `full.rs`). Q3, Q5, Q6 and Q7 were not run on three cores (Q6's B1 hit is incidental). **Q4 on three cores has no verdict**: every row was cut at the 3,000,000-state cap under both readings (attachment, lines "14 Q4 Eventually fairness: CUT" and "14 Q4 Weak fairness: CUT"). The third core's effect on revoke progress, two stream cores against one revoker, is unknown within these bounds. No sentence of this note or of ADR 0012 that says structure A "passes every property" covers three-core Q4.
- **Q4 on two cores** used one stream core, a finite stream (the three-call program [derive 2 into 5, delete 5, derive 2 into 5]) and the endless one, *N* = 2, a ring of 2, revoke target slot 2, and *D* up to the six frames below slot 2 in `fan`. The finite stream holds at most two derives; the design sized it to ⌈*D*/*B*⌉ + 2, which is more than that for every initial state used, so the stream is shorter than the one the bound asks for. In `fan` slot 5 is occupied (`State::fan()` fills slots 3 to 8), so the stream's first derive is refused with *occupied* and its delete removes one of the revoke target's descendants: the claim that Q4 ran with *D* = 6 holds for the number of descendants when the revoke starts, and the stream lowers it to 5 before an add succeeds. The result says nothing for a larger *D* than the initial states have, nor *B* above 2, nor two stream cores (that is the three-core case, cut).
- **Eventually *held* is not exhaustive.** `Scc::fair` (`progress.rs`) judges fairness once for a whole strongly connected component. That is exact for Weak. It is not exact for Eventually: a sub-cycle of a component can be fair when the whole component is not, and the search does not look for it (the refinement of Emerson and Lei is not done). A violation Eventually reports is real; a *held* may hide a fair sub-cycle (*reasoning* from the function, a.3). The blocking-row *held* cells under Eventually (b.3.3) are therefore weaker than they read; the Weak verdicts are exact in this respect.
- **Q3** ran in the two-core 18-call pool with notify, consume and guest steps; the property held on all 14 rows, on the rerun after the ledger fix (b.1). *N* and the ring in {1, 2}; one queue, one guest context; no hostile consumer-index store; indices never wrap. Q3 was not run on three cores.
- **Q5's delivery race** appears in the two-core pool (the first A run's counterexample shows the pool had notify and revoke together), and held on all 14 rows. It is not run on three cores, and a delivery that falls back to the context's current queue is not modelled (a.5).
- **Q7**: the second form, a wait on a stop that cannot take effect, is unreachable; contexts and stops are not modelled (a.2). The result is about locks only. Q7 on a structure with more locks than the four is not claimed.
- **The derive's check is one atomic step** and the walk cannot be torn (a.4). A B-structure whose walk is read with no lock could fail in a way the model cannot show.
- **Calls and refusals no run reached.** Both attachments end with the explorer's report "bounds never reached (spikes-8)" (the three-core one, headed "A row", is for the A row only; the B rows rest on the reasoning about the pool; the report is fed by the property runs only, not by Q4's graphs, so it does not count Q4's three-call stream core): a program of 3 items (met only by Q4's stream core); a derive refused at the depth limit; a derive refused because the window is closed. Every derive in the pools has the frame in slot 2, at depth 1, as its source (`Pool::full`, `program.rs`), so the depth-limit refusal is never met; no call in the pools closes a window, so the closed-window refusal is never met. No pool call derives a domain capability (a source in slot 1 or 4), so Q2's "no add after the mark" was not exercised by a copy of the domain capability being derived. No verdict covers these.
- **`Peek` is needed to separate the reclamation points, and it is not in the full runs' pool** (`full.rs` asserts the pool has no `Peek`, read here). The matrix's Q1 and Q2 cells therefore cannot tell *immediate* from *quiescent* (b.2), and say nothing on whether freeing immediately is unsafe: that rests on the broken variant alone.
- **Weak memory** (a.6, W1 to W7): every step is sequentially consistent; no verdict holds under a weaker model.
- **Index and generation wrap-around** (a.4): never reached.
- **Kani was dropped** (the spike README, "How to run": the check of Q1, Q2, Q5, Q6 and Q7 did not finish within 10 minutes; the attempts' output is not attached). There is **no independent cross-check** of the explorer or of any verdict: the model, the properties and the variants were written by the same hand; the evidence that a check can fail is the nine broken variants, each rejected on at least one structure by the spike's tests (b.7), which shows that the check can fail, not that the property holds elsewhere.
- **The code the runs ran on differs.** The two-core matrix is on `01ecee1` plus the Q3 fix; the three-core run is on the code of `4fa14c3`, before the refactor `01ecee1` and the Q3 fix, and was not repeated (b.1).

## b.6 Locks per call

Measured here: `cargo test --lib --release -- --nocapture` in `spikes/interleavings` (output: [`small-run-lib-tests.txt`](../../chunks/030-adr-0007-interleavings/attachments/small-run-lib-tests.txt)). The test `the_small_report_lists_each_property_per_structure_and_reclamation` explores two cores, 6 calls, programs of at most two, the `mixed` and `chain` initial states, 3,528 program sets, and prints the explorer's count: **A 1.00, B1 1.26, B2 1.28, B3 3.77** lock acquisitions per call (B3 3.72 in its two quiescent rows; the other rows of a structure agree to the digit shown). They are counts from one small pool, not from the full runs (those attachments carry no lock counts), and not a time; part c uses them as the cost. B3's count includes the locks of the ancestor path of a derive's source (`locks.rs`, `need`).

## b.7 Sources

- `docs/chunks/030-adr-0007-interleavings/attachments/run-two-cores.txt` and `run-three-cores.txt`, read in full; `small-run-lib-tests.txt` (the spike's own tests, which include the nine broken-variant tests, all of which reject their variant); the commits named.
- `spikes/interleavings/src/full.rs` (initial states, pool, Q4 program shapes), `progress.rs` (`derive_stream`), `program.rs` (the pools), `progress.rs` (`Scc::fair`), `model.rs` (`State::fan`, `derive`), read for the run's parameters and the limits stated above.
- [a-model.md](a-model.md), for the properties, the model and the bounds.
