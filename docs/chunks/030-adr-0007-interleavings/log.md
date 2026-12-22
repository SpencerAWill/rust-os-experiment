# 030 log: Do ADR 0007's destroy, revoke, derive and notify rules hold under interleavings?

- **Status:** Historical: PR #185 (2026-12-22)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-21T23:03Z decision tool: hand-written exhaustive scheduler, no dependencies; sequentially consistent schedules only, G.3 ordering stays argued and unverified (maintainer, brainstorm)
- 2026-12-21T23:03Z decision location: new host-only spike spikes/interleavings/, capability-model untouched (maintainer, brainstorm)
- 2026-12-21T23:03Z decision scope: the issue's four properties plus map/unmap and set-event-queue unbind reference cases; no TLB shootdown, devices, batch or alarm structures (maintainer, brainstorm)
- 2026-12-21T23:03Z done lessons: docs/chunks/**, docs/research/**, docs/adr/**, spikes/** -> docs-3, interfaces-1, interfaces-2, interfaces-3, interfaces-5, specs-1, specs-2, specs-3, specs-10, specs-11, spikes-7, spikes-8
- 2026-12-21T23:03Z decision tier: full, a research chunk is never light
- 2026-12-21T23:06Z decision grill, main session's calls from the cold read: stepped ops are re-issue loops; guest actor steps added; blocking and try locks both modelled with Q7 deadlock freedom; progress by cycle search under weak fairness, derive stream K=ceil(D/B)+2; fixed initial states; 20M-state cap with ordered bound cuts; quiescent = any step outside a call or a finished core; alarms dropped from the model; D names the descendant count
- 2026-12-21T23:08Z decision grill, maintainer: ADR 0012 is written always and amends only the named ADR 0007 items; choice rule is simplest that passes in the order A, B2, B1, B3, with contention counted in lock acquisitions per call
- 2026-12-21T23:08Z decision grill: ADR 0012 replacing single ADR 0007 items has precedent in ADR 0008 (amends 0003's riscv64 row only); structure C stays out; no question left open
- 2026-12-21T23:10Z decision spec approved by the maintainer; Accepted (2026-12-21)
- 2026-12-21T23:11Z decision spec amended (maintainer approved): spike check needs a declared run and a bare-metal bin, so R4 now has a forbid(unsafe_code) library plus a crate-layout-style stub binary with the one unsafe entry attribute; found while planning
- 2026-12-21T23:12Z decision plan accepted: 13 steps (builder 1-8, main 9-10 and 13, researcher 11-12); Kani only as a cross-check in step 8 (user said it is installed); #182's text is for the maintainer to edit
- 2026-12-21T23:14Z done step 1: scaffolded spikes/interleavings (Cargo.toml with aarch64-declared run, toolchain, lib.rs forbid, stub main.rs, README, spikes/README line); spike check and check-docs green. Test-first: check-docs failed 4 problems with the Contents line and no README; spike check failed 'no [[package.metadata.spike.run]] table' on a run-less Cargo.toml.
- 2026-12-21T23:17Z done step 2 tests written first against stubs: 20 of 22 failed (e.g. q6_cycle left Ok(()) right Err(Cycle); derive_refusals Ok vs Err); delete_of_a_root_child and delete_removes_the_records passed vacuously on stubs (stub leaves state as it was); now implementing
- 2026-12-21T23:18Z decision step 2: clippy --all-targets fails on the no_std bin (spikes-7), used --lib --profile test -D warnings, clean. Q2 also flags any live slot with added_after_mark at once. Revoke deleting a Domain descendant runs a destroy unit as its unit. raw_add/raw_record/raw_bind are the unchecked constructors broken variants will use.
- 2026-12-21T23:18Z done step 2 done: model.rs, invariants.rs, lib.rs; 22 tests pass
- 2026-12-21T23:22Z done step 3: program.rs, steps.rs (structure A, one call = one step, destroy frees at its last unit), explore.rs (test-only DFS with schedule-count memo, state cap min(20M, 4GiB/entry_bytes), deadline, Q7 check, bounds report). Test-first: with the explorer taking only the first enabled core, two_derives_into_one_slot_reach_both_orders and a_two_core_schedule_count_is_the_interleavings failed; restored, 34 tests pass. A, 2 cores, 4 calls, <=2 items: 1600 runs, 23144 schedules, 24672 states.
- 2026-12-21T23:22Z decision step 3: notify, consume and guest steps are left to step 5 (the call set here is derive, delete, revoke, destroy, map, unmap, set event queue); visited set is per program set (cleared each run), the memo doubles as schedule counter; explorer is generic over an enabled hook so Q7 is testable
- 2026-12-21T23:22Z surprise step 3: the small-set report never reached: program of 3 items, derive refused at depth limit, window closed, call refused on a destroying domain (spikes-8 list; the full pool and len 3 are for step 9)
- 2026-12-21T23:29Z done step 4 test-first: with locks::need returning no locks, b1/b2/b3 'lock stops the revoke between check and add' tests fail (b1: panicked at steps.rs:511 assertion on Err((2,_)); b2 'the mark waits on the tree: Ok(())'; b3 'the mark waits on slot 2: Ok(())'), the no-lock baseline violates Q6 (BadLink); now writing need()
- 2026-12-21T23:30Z done step 4 done: Structure::{A,B1,B2,B3}, LockMode::{Blocking,Try,Off}, Reclaim::{Immediate,Quiescent}, Opts, locks.rs (need per structure), explorer collecting mode and survey(). Small set (2 cores, 6 calls, <=2 items, mixed+chain inits, 3528 sets): A, B2, B3 hold Q1 Q2 Q5 Q6 Q7 in both reclaim variants and both modes; B1 fails Q6 (derive 3->7 vs delete 3: add under a deleted parent, schedule [0,1,0]); try mode shows retry cycles (Q4 is step 6). Locks/call: A 1.00, B1 1.26, B2 1.28, B3 3.77
- 2026-12-21T23:30Z decision step 4: quiescent counters kept as a set of cores yet to leave a call (a counter would make every path a distinct state); in A both reclaim points coincide; B1 derive locks only the destination table (ADR 0007 decision 7), so a source in the other table is unlocked; 'takes no lock' baseline is LockMode::Off; calls hold locks from the step that takes them to their last (two-phase), steps take their missing locks atomically so a deadlock needs locks held across steps
- 2026-12-21T23:30Z lesson? Q1 and Q2 do not separate Immediate from Quiescent while every access is under a lock: the reclamation difference only shows with an access outside the locks (the step 7 variants); do not read 'Immediate held' as evidence for it
- 2026-12-21T23:35Z done step 5 test first: a_failed_run_with_no_unpublished_path_loses_a_bit fails with stub q3: panicked notify.rs:473 'Ok((7, 18))' (explorer found no violation)
- 2026-12-21T23:35Z done step 5 done: notify.rs (protocol, Queue/Local state in Config, q3), Call::{Notify,Consume,GuestSwap,GuestStoreCons,GuestOr}, Q3 as property index 4; 45 tests pass. Q3 holds on the unbroken protocol: 2 cores, <=2 calls from a 6-call pool, N in {1,2}, ring in {1,2}: 7056 sets, 8.5M schedules. locks.rs got a one-arm edit (exhaustive match).
- 2026-12-21T23:35Z decision step 5: OR modelled as load + compare-and-swap (x86 loop) so a guest store between them fails the run; per-queue lock held for the whole notify call; C3-C5, G1, G2 not modelled; publish point = start of a notify only; state.notify fields reused, ledger (sent/seen) is checker-only; notify calls bypass structure locks
- 2026-12-21T23:42Z done step 6: progress.rs (test-only): state graph with self-loop edges, Tarjan SCCs, fairness Weak (continuously enabled core steps) and Eventually (spec wording: enabled anywhere in the cycle => steps); Q4 clause 1 = count of revoke iterations that delete a descendant vs ceil(D/B), D read at the first successful mark; clause 2 = fair cycle with revoker retry or starved while blocked; Q3 delivery = fair cycle with notify pending. Test first: hand 3-state ring failed 'left: 0 right: 1' with stub. 54 tests pass.
- 2026-12-21T23:42Z decision step 6: Q4 results, chain+mixed inits, B in {1,2}, K=ceil(D/B)+2 finite derive stream (<=4): A, B2, B3 hold both clauses in blocking and try; B1 fails clause 1 count 4>3 (a derive in the other table adds under a marked slot, e.g. schedule [2,0,0,0,0,0,2,0,0,0,0]). Endless stream (looped derive,delete): A holds; B1/B2/B3 try mode: clause 2 FAILS (revoker retry loop, fair under both readings); blocking: holds under Eventually, fails under textbook Weak ('starved while blocked': lock free only between stream calls) so B2/B3 need a fair (queue) lock or the spec's reading. Q3 delivery: no fair cycle on 2 sets incl. looped guest OR.
- 2026-12-21T23:42Z surprise step 6: D must be read at the first mark step that is not a try-lock retry; reading at the retry gave a false count violation in try mode. A looped core must not count as pending (a looped consumer gave a false Q3 finding).
- 2026-12-21T23:42Z lesson? A cycle search needs per-state pending flags and a fairness definition: textbook weak fairness lets a blocked-lock revoker starve between a looping core's calls; spec wording (enabled anywhere in the cycle => steps) excludes it. State which one a Q4 verdict used.
- 2026-12-21T23:48Z done step 7: variants.rs (Variant enum, nine tests) plus switches in steps/locks/notify; test first: with with_variant a no-op all nine variant tests fail ('X accepted under ...'); with only GateRemoved's switch a no-op q3_the_notify_gate_removed fails, restored. 63 tests pass, one rejected line per variant. Rejected under: Q2 MarkOutside B1,B2,B3 (Quiescent); Q1 FreeEarly B1,B2,B3 (Quiescent opts); Q5 UnbindUnserialised A,B2; Q3 GateRemoved A; Q3 UnboundedOr A (N=1); Q4c1 SweptDerive A (B=1 loop, B=2 count); Q4c2 TryRevoke B2 blocking; Q6 ReattachDeleted B1,B2,B3; Q7 OppositeOrder B1
- 2026-12-21T23:48Z decision step 7 model additions: Call::Peek (lookup under no lock, then read the table; State::touch sets Domain.stale, Q1) since every real call is under its locks, B1 included (destroy always needs both tables); a delivery remembers the frame bound to queue domain 1 (Local.bound) and writes to it at C2/C2B, Notify.late_write -> Q5; unbinders (delete, destroy, set event queue, revoke units) wait for the per-queue lock in every lock mode; Delete split in two steps only under ReattachDeleted; Opts.variant, with_variant
- 2026-12-21T23:48Z lesson? A broken-variant check for Q1 needs an access outside every lock: even B1's destroy takes both tables (the original capability sits in the owner's table), so a derive's source read never races a free. Q2 and Q1 are both seen in one state when the add is the call's last step (the quiesce frees at once): give the destroy two units so Q2 shows first (check_all reports Q1 first).
- 2026-12-22T00:01Z done interleavings note part a: sources read. reference/text: intel-sdm 325462-093 Vol3A 11.2.2 (read, p.11-7), arm-arm B2.3 intro only (version in manifest unconfirmed), riscv-isa-manual 20261127 Vol I 3.1 and 3.1.1.3 PPO rules 1-13 (read). Nevill thesis fetched from barrelfish.org/publications/nevill-master-capabilities.pdf and pdftotext'd: Sec 2.1 Fig 2.3 'copy occurs between two steps of a revoke', owner as 'synchronization point', Sec 2.4 'must continue to completion', Sec 3.1 'in-delete' all confirmed. Its real title is 'An Evaluation of Capabilities for a Multikernel' (spec says Capability Systems in a Multikernel). Blackham et al 2012 full text from trustworthy.systems/publications/nicta_full_text/5391.pdf read via pdftotext (damaged xref, text recovered): 're-executing the original system call' and 'Forward progress is ensured by deactivating the endpoint' (3.3) confirmed; section numbers of 2.x passages not independently confirmed (two-column extraction).
- 2026-12-22T00:01Z surprise spike vs spec wording for part a: (1) Q7's 'wait on a stop that cannot take effect' is unreachable, contexts' stops are not modelled; (2) Pool::full has no notify or consume calls, Q3 has its own pool and Q3 runs on State::base only; (3) the modulo-2^32 gate arithmetic is never exercised past wrap; (4) a B step takes all its locks at once, and a derive's check (all refusals, ancestor walk) is one atomic step, so only check-to-add races exist.
- 2026-12-22T00:03Z done wrote docs/research/interleavings/README.md and a-model.md (Draft, 2026-12-21). check-docs: 1 problem, only that docs/research/README.md does not list interleavings/ (step 13's). typos: clean. grep for plan/step/decision: only the word 'decision'/'step' in generic or ADR-item use, no citation of the chunk's own docs. Weak-memory claims W1 to W7 all marked unverified here.
- 2026-12-22T00:03Z decision spec §11 citation corrected: Nevill's thesis is 'An Evaluation of Capabilities for a Multikernel' (found by the step 11 researcher reading it from the publisher); the research index line is added in step 11's commit so check-docs stays green, step 13 keeps the rest of R10
- 2026-12-22T00:14Z decision step 8 DROPPED: Kani 0.68.0 harness (symbolic core choice, Q1/Q2/Q5/Q6/Q7 after each step, State::chain, B2 Quiescent ReattachDeleted, 2 cores 1 delete each) did not finish: bound 6/unwind 14 killed at 600s wall (memory delta ~56MiB), bound 4/unwind 13 killed at 600s (memory delta ~2GiB). Run: cargo kani --lib (bin is no_std and fails duplicate panic_impl). unwind 8 fails an unwinding assertion in locks::closure1. kani.rs, lib.rs mod and Cargo.toml check-cfg removed; README notes it. R1 unaffected.
- 2026-12-22T00:14Z lesson? Sandbox: ps, top, ulimit -v/-d fail, so a per-process RSS watchdog is impossible; use python subprocess with start_new_session + killpg, polling vm_stat (Anonymous pages + Pages occupied by compressor) delta and wall clock. No GNU timeout on macOS. Kani needs cargo kani --lib for a no_std bin+lib crate.
- 2026-12-22T00:19Z decision Full-run entry points in spikes/interleavings/src/full.rs (cfg(test), ignored): full_two_cores, full_three_cores, sample_cost; env INTERLEAVINGS_{ROW,DEADLINE_SECS,STATE_CAP,LEN,PARAMS,COMMIT,CORES}. Pool::run adds notify/consume/guest steps (18 calls); 3 cores use Pool::full (no notify side; combos B only). Q4 gets its own deadline; 2-core Q4 stream is one core's program (<=2 derives). progress::descendants made pub(crate).
- 2026-12-22T00:19Z surprise Sampled cost (unbiased stride sample, 1 combo = B1 N2 ring2): 2 cores len3 = 114M runs, ~7-10 h per combo, x8 combos x14 rows infeasible; len2 = 351k runs ~0.05-0.08 ms/run, ~20-30 s per combo. 3 cores len2 = 11.4M runs, ~0.6-1.1 h per combo (B only: 2 combos); 3-core Q4 graph (B2, endless streams) hit the 3.1M state cap in a 20 s sample.
- 2026-12-22T00:21Z decision spec §4.4 amended (maintainer approved, asked in stage 4): two cores run all properties at program length 2 (B, N, ring in {1,2}); three cores run Q1, Q2, Q4 at length 2 with B=1; length 3 is not covered (measured: about 7 to 10 hours per combination per row at two cores length 3)
- 2026-12-22T00:59Z decision interleavings: A's Q5 counterexample was a model gap (A revoke is one step, ph always 0, so unbind_waits skipped it); fixed: revoke unbinds always in A, at ph!=0 in B. B3 Q7 deadlock = locks taken in step order, no global order (revoke 2 holds {2} wants {3,4}; revoke 0 holds {0,3,4} wants {2}); pinned by test, semantics unchanged
- 2026-12-22T01:05Z done step 9 (two cores): 14 rows ran at length 2, none cut or killed (peak 336 MiB). A held Q1-Q7 and Q4 under both fairness readings after the A revoke fix (4fa14c3; first run showed a model-bug Q5 counterexample). B2 held Q1-Q3,Q5-Q7 and Q4 clause 2 under Eventually (blocking). B1 failed Q6 (derive under a parent being deleted, schedule [0,1,0]). B3 blocking failed Q7 (deadlock: lock order not enforced in the model; maintainer chose to report as is). Every B row failed Q4 under Weak; every try-mode row failed Q4 under Eventually. Full matrix attached. (see attachments/run-two-cores.txt)
- 2026-12-22T01:05Z decision maintainer chose: report B3's deadlock as is (the model takes B3's locks in step order, no global order; not a verdict on B3 with an enforced order). Three-core run not started; waiting for the maintainer's choice.
- 2026-12-22T11:28Z done step 9 (three cores): 14 rows ran at length 2, B=1, state cap 3M, commit 8a64eb1; none killed (peak 3916 MiB). Q1 and Q2 held in all 14 rows (3796416 program sets per initial state, none cut). Q4 CUT at the state cap in all 28 parts (both readings, every row): no three-core Q4 verdict. B1 also showed the Q6 BadLink counterexample (two derives and a delete on one parent, schedule [1,2,1]). Matrix attached. (see attachments/run-three-cores.txt)
- 2026-12-22T11:28Z lesson? the sandbox refuses nice (setpriority), so a guard cannot lower a run's priority; memory and time caps still work
- 2026-12-22T11:33Z surprise Step 12: the two-core full runs used Pool::run (18 calls, with notify, consume, guest) from chain, fan, mixed, and Peek is in no run pool (full.rs asserts it): a-model.md a.3/a.5 said Q3/Q5 run on the notify pool from base only; corrected there. The matrix's Q1/Q2 cannot separate immediate from quiescent.
- 2026-12-22T11:33Z surprise Step 12: B1 Q4 clause 1 failure (count 4>3, stream up to 4 derives, logged 23:42Z at 6e52a36) is not reproduced in the two-core matrix (stream <=2 derives): B1 Q4 Eventually blocking reads held there; note says so and does not claim B1 passes clause 1 for longer streams. A's Q4 Weak pass is by model construction (A's call is one atomic step, no waiting).
- 2026-12-22T11:33Z done Step 12: wrote docs/research/interleavings/b-results.md (112 two-core + 56 three-core verdict rows, grep -c checked, X1-X3 counterexamples) and c-choice.md (A + quiescent by the rule, B2 runner-up, ADR 0007 items 7 and 11 need change, 4/5/9 do not; no other-kernel comparison, none sourced); README table and a-model.md a.3/a.5/a.8 updated; check-docs 0 problems, typos clean. Status Draft.
- 2026-12-22T11:35Z done step 13 and final verification: ADR 0012 written, ADR 0007 annotated, index entries and Draft statuses done; full cargo xtask ci exits 0 at 7b77b0d.
- 2026-12-22T12:36Z done review review-spec 0/3/4: R1 three-core Q4 CUT, no amendment/deviation; ADR fair-lock rule rests on A's vacuous Weak pass; README status stale; log cited by timestamp; a.5 'four initial states'; ci not re-run after 01ecee1
- 2026-12-22T12:36Z done review review-docs 0/4/4: spike README status+contents; open-questions.md row stale; docs-3 spec/plan citations in note; nits: i-cores/j-devices pointers, ADR B2 try-mode wording, B3 wording, Q4 caveat
- 2026-12-22T12:36Z done review review-sources 0/7/6: fairness names (Eventually=strong); spec wording attribution; Eventually held not exhaustive (whole-SCC); unreached bounds; slot-5 fan claim; ADR B1/B2 wording; SC vs x86 sentence
- 2026-12-22T12:36Z done review review-code 0/2/2: Q3 ledger seen bit cumulative cannot catch repeat-badge loss; depth-limit and window refusals never reached, not in b.5; nits: no domain-cap derive in pool, README status
- 2026-12-22T12:36Z done review review-security 0/1/0: stub binary lacks deny(unsafe_code) (R4)
- 2026-12-22T12:36Z done review review-conditional 0/3/1: concurrency: ADR 0012 lacks table-lock vs per-queue-lock order; fairness covers table lock only; interrupts unaddressed; nit FIFO vs starvation-free
- 2026-12-22T12:41Z decision review fix Q3: seen bits cleared at each new send (P_START, GuestOr; the only two places sent is set). Test a_lost_repeat_of_a_consumed_badge_is_caught is hand-built on a Config: the program-level form (notify,notify / consume,guestor) passed before the fix because the first notify's loss is also reachable. Before fix: left Ok(()) right Err(Q3Lost). Also unsafe_code=deny in spike Cargo.toml; spike check ok. Rerunning 2-core matrix on 01ecee1+uncommitted fix.
- 2026-12-22T13:15Z done review fix rerun: two-core matrix (14 rows, length 2, one row per process) on 01ecee1+uncommitted fixes: all 42 MATRIX verdict lines identical to the old attachment (only a ' (2 cores)' suffix in the line label). Rows 20-236s... see attachments/run-two-cores.txt; peak delta 471MiB (B2,immediate,try); none killed.
- 2026-12-22T13:15Z decision spec R1 and §4.4 amended (maintainer approved in stage 5): three-core Q4 was cut at the 3M state cap in all 28 parts and gets no verdict; ADR 0012's fair-lock rule is reworded as an obligation for #182, not a result, since A's Weak Q4 pass is by construction
- 2026-12-22T13:20Z done re-ran 'cargo test --lib --release -- --nocapture' in spikes/interleavings (72 passed, 3 ignored): the small-run report prints locks/call A 1.00, B1 1.26, B2 1.28, B3 3.77 (quiescent B3 3.72) over 3528 program sets, and the nine broken-variant tests reject; output attached (see attachments/small-run-lib-tests.txt)
- 2026-12-22T13:22Z done review fixes A-L applied to the interleavings note parts a-c, ADR 0012 (fairness naming, SCC limit, three-core Q4 no verdict, fair lock as obligation, lock-order/queue-lock/interrupt obligations, unreached bounds, fan slot-5 caveat), spike README, open-questions, i-cores, j-devices, ADR 0007 annotation; check-docs 0 problems, typos clean
- 2026-12-22T13:22Z lesson? a doc that names a fairness reading must say which of weak/strong the code implements (Scc::fair: Eventually = enabled_any = strong); the spec's name and gloss disagreed and three documents inherited the gloss as 'the spec's wording'. Also: slicing a table row with s.index('| Q5 |') from the start of the file hit an earlier table; anchor edits at the row's own start
- 2026-12-22T13:25Z decision review round 2: plan Deviations, spec 8/9 and ADR index line fixed by the main session; log line 'Rows 20-236s' (step 9 two-core entry) is superseded by the re-run: rows 92-150 s (attachment run-two-cores.txt)
- 2026-12-22T13:25Z lesson? an amendment that cuts a requirement edits spec 8 and 9 in the same commit; an ADR index line repeats the ADR's own hedge
- 2026-12-22T13:26Z surprise Round 2 docs fixes: derive_stream and endless_stream are in progress.rs not program.rs; full runs' cap is Run::cap (full.rs), explorer tests' is state_cap(); three-core 'bounds never reached' is the A row only. ADR 0012 gains obligation 5.4 (no wait for another core's ack while holding the table lock); aarch64 broadcast TLBI claim is unverified beyond TLBI VAE1IS existing (arm-arm M.d C5.5.60).
- 2026-12-22T13:29Z done review review-spec 0/0/0: Round 2: earlier findings fixed; CI re-run pending
- 2026-12-22T13:29Z done review review-conditional 0/1/1: Round 2: 5.4 must cover the per-queue lock; plain-words nit; fixed in 3042b0a
- 2026-12-22T13:29Z done review review-sources 0/1/1: Round 2: never-reached report excludes Q4 graphs; cite I.3 in 5.4; fixed
- 2026-12-22T13:29Z done review review-conditional 0/0/1: Round 3: nit, plain words name the per-queue lock; fixed
- 2026-12-22T13:31Z decision recurred: specs-7 (030, review-spec: amendment without Deviation or §8/§9 edit); wording sharpened with the §8/§9 clause
- 2026-12-22T13:31Z decision recurred: docs-3 (030, notes cited the chunk's own spec, plan and log); #56 comment NOT posted: gh fails in the sandbox (config read denied)
- 2026-12-22T13:31Z decision recurred: docs-8 (030, stale deferrals j-devices:83, items-and-verdicts:15); NOT recorded in docs-8: two entries need an enforcement field and a follow-up issue, and gh fails in the sandbox; maintainer to decide
- 2026-12-22T13:31Z decision recurred: spikes-8 (030, never-reached bounds disclosed late; report's feeding runs); wording sharpened
- 2026-12-22T13:31Z decision lessons added: spikes-11 (fairness reading), spikes-12 (cumulative ledger, variants), interfaces-7 (rule applied to every lock), tooling-28 (sandbox caps); docs-5 not touched: ADR index hedge line dropped as a one-off, none
- 2026-12-22T13:31Z decision trace: review-conditional F1/F2 -> interfaces-7; review-sources should-fix (file name, caps, never-reached feeds) -> spikes-8 sharpened, docs-3; review-code Q3 -> spikes-12; none: Q4 three-core cut (a bound, amended in spec)

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 2
docs = 2
spec = 3
conditional = 3
sources = 2
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 2
nit = 2

[findings.security]
blocker = 0
should_fix = 1
nit = 0

[findings.docs]
blocker = 0
should_fix = 4
nit = 4

[findings.spec]
blocker = 0
should_fix = 3
nit = 4

[findings.conditional]
blocker = 0
should_fix = 4
nit = 3

[findings.sources]
blocker = 0
should_fix = 8
nit = 7

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 4
ids = ["docs-3", "docs-8", "specs-7", "spikes-8"]

[simplify]
files = 5
lines = 92

[tokens."builder"."claude-sonnet-5-5"]
input = 444
output = 309153
cache_read = 15678227
cache_create = 1258568

[tokens."main"."claude-sonnet-5-5"]
input = 616
output = 163501
cache_read = 28824578
cache_create = 822347

[tokens."main"."claude-sonnet-5-6"]
input = 8
output = 2061
cache_read = 161781
cache_create = 50102

[tokens."researcher"."claude-sonnet-5-5"]
input = 228
output = 119426
cache_read = 10251955
cache_create = 449610

[tokens."review-code"."claude-opus-5-5"]
input = 112
output = 35360
cache_read = 3218201
cache_create = 291152

[tokens."review-conditional"."claude-opus-5-5"]
input = 66
output = 24197
cache_read = 1042364
cache_create = 162283

[tokens."review-docs"."claude-sonnet-5-5"]
input = 34
output = 11404
cache_read = 475207
cache_create = 110957

[tokens."review-security"."claude-opus-5-5"]
input = 40
output = 9208
cache_read = 514000
cache_create = 74834

[tokens."review-sources"."claude-opus-5-5"]
input = 198
output = 50947
cache_read = 6438241
cache_create = 301039

[tokens."review-spec"."claude-sonnet-5-5"]
input = 50
output = 18648
cache_read = 858623
cache_create = 164686

[tokens."spec-reader"."claude-opus-5-5"]
input = 12
output = 4930
cache_read = 114157
cache_create = 37116
```
