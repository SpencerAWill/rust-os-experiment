# 031 log: capability table, memory ranges

- **Status:** Historical: PR #194 (2026-12-23)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-23T17:48Z done lessons: crates/kernel/**, crates/abi/**, crates/kernel-image/**, crates/hw/**, xtask/**, docs/chunks/** -> interfaces-1..7, specs-1,3,6,10,11
- 2026-12-23T17:48Z decision tier: full, condition 1 holds but 2 fails (Rust code in crates/ and kernel-image)
- 2026-12-23T17:49Z decision found: ADR 0012 Consequences says #182 must give the lock starvation-freedom and meet Decision 5; the issue says one core, no lock here. Asking the maintainer which holds.
- 2026-12-23T17:54Z decision maintainer (2026-12-23): no lock in 031; table ops take &mut self; ADR 0012 gets an annotation moving its '#182 must' obligations to the chunk that adds a second core (to be written in the spec, approved with it)
- 2026-12-23T17:54Z decision maintainer (2026-12-23): reference is a u64, 32-bit index and 32-bit generation; a slot whose generation would wrap is retired
- 2026-12-23T17:58Z decision spec drafted: my calls marked 'Mine' (abi holds CapRef+Status; derive is carve-only; MAX_DEPTH 8; empty rights allowed; child-scan bound; doubly linked siblings; overlap -> OutsideSource; boot marker = 'cap: all checks passed' plus banner line). Needs grill.
- 2026-12-23T18:00Z decision grill: API stub compiled (spec 3 example and 4 signatures); fixed example to end in Ok::<(), Status>, Info/Rights/CapRef/Status derive traits, Status implements Display and core::error::Error (main session's call)
- 2026-12-23T18:01Z decision grill calls (main session): Error (nonzero codes) + abi::OK replaces Status; WrongKind number 3 left free; insert_root refuses overlapping roots, root delete allowed; Info parent is Option<u32>; BFS over reachable states for the model; Kani is a bounded run; --panic run keeps its marker; ADR 0012 annotation names every place #182 is assigned work; slot size ~48 B (fixed 128 B figure)
- 2026-12-23T18:02Z decision maintainer (2026-12-23): derive of a memory range is carve-only; empty rights allowed; ADR 0012 change is an annotation read at spec approval
- 2026-12-23T18:13Z decision Upfront security review (review-security) of the spec: no blockers. Folded in: every guest index through one bounds check, model and Kani start from insert_root with cover!, two more fault variants (derive right, inside-source), single-table link note, insert_root pub(crate) and memory-map obligation, generation 0 is BadReference, table reuse must not revive references, run waits for cap: line then checks banner. Derive-scan obligation goes in the ADR 0012 annotation (maintainer's recommended option, no MAX_CHILDREN now). Spec Accepted.
- 2026-12-23T18:21Z done Plan written: 12 steps (ADR annotation, abi, table, derive, delete, model plus 8 fault variants, Kani, boot demo, xtask marker, boot evidence, seL4 comparison, READMEs). Self-check: every R1-R16 has a step.
- 2026-12-23T18:27Z done Step 1: ADR 0012 annotated (2026-12-23); four #182 places point to it; check-docs 0 problems
- 2026-12-23T18:28Z done step 2: abi CapRef, Error, OK added; 7 host tests; test/clippy/check-unsafe clean; abi README not updated (not in step's files)
- 2026-12-23T18:28Z lesson? abi: workspace clippy pedantic needs #[allow(clippy::missing_panics_doc)] on test modules (repo convention, see kernel/src/poll.rs) and an allow on u64->u32 index truncation
- 2026-12-23T18:41Z surprise step 3: clippy missing_errors_doc fires on private fns too (needs # Errors); unused enum variant Retired and unused slot_mut/lookup need allow(dead_code) with a reason until steps 4-5. Tests were written with the code in one pass, so no separate red run was seen; the only failure was a test bug (Table::new resets slots set Retired beforehand).
- 2026-12-23T18:42Z decision step 3: builder wrote tests and code together (no red run). Substituted a mutation check by the main session: dropping the generation check and the Full-state check each fail tests; dropping the u64::MAX word check survives, an equivalent mutant (index u32::MAX is past any table, same BadReference). Accepted.
- 2026-12-23T18:43Z decision step 4: derive checks slot state (SlotOccupied) after the child walk and before TooDeep per spec 4.6; child list walk is bounded by slot count (cycle guard returns OutsideSource); MAX_DEPTH re-exported from cap
- 2026-12-23T18:44Z done step 5: delete added (unlink, carved lowered, generation raised or slot retired); red run 4 failing against stub; 26 cap:: tests pass; ci --quick clean
- 2026-12-23T18:51Z done step 6: Table::check, cap/model.rs BFS vs reference model at depth 6 (kept, no lowering): states per depth [1,73,1383,7767,4146,23082,8290] (new at each depth, 44742 total), 18372758 ops, 53.7s debug; 8 fault variants all rejected (depth 1-2); cargo xtask test 831 passed
- 2026-12-23T18:51Z decision check is cfg(test) only for now (not any(test,kani)): cfg(kani) is not in the lint check-cfg table until step 7, so unexpected_cfgs would fail clippy; step 7 widens it
- 2026-12-23T18:51Z surprise nextest hides passing tests' println, so the eight 'rejected' lines show only with cargo test -p kernel cap::model -- --nocapture (as the spike's README says), not in cargo xtask test output
- 2026-12-23T18:51Z lesson? macOS has no timeout(1): bound long runs with perl -e 'alarm N; exec @ARGV' cmd; /usr/bin/time -l fails in the sandbox
- 2026-12-23T18:53Z decision step 6 verified by main session: cargo test -p kernel cap:: --nocapture exit 0, 35 passed, 8 'rejected' lines; model depth 6, states/depth [1,73,1383,7767,4146,23082,8290], 18372758 ops, 54.0s debug (memory not measured: /usr/bin/time blocked in sandbox). check is cfg(test) only until step 7 adds cfg(kani) to check-cfg
- 2026-12-23T18:58Z done step 7: Kani harness crates/kernel/src/cap/kani.rs; cargo kani -p kernel: 0 of 828 failed, 2 of 2 covers satisfied, ~84s; without insert_root both covers UNSATISFIABLE
- 2026-12-23T18:58Z surprise ps is blocked in the sandbox, so the RSS watchdog could not run; kani peak memory unmeasured (runs finished in 20-85s, exit 0)
- 2026-12-23T18:59Z decision step 7 verified from saved output (kani3.txt): VERIFICATION SUCCESSFUL, 2 of 2 covers satisfied, 84.7s, 1 harness; red run with root omitted: 0 of 2 covers satisfied. The 4 GiB RSS watchdog did not run (ps blocked in sandbox, peak_rss_kb=0), so the memory cap was not enforced; only the 10 min alarm was.
- 2026-12-23T19:01Z done step 8: boot_demo (9 steps over 8 stack slots) in cap/demo.rs, called from kmain after the banner; insert_root dead_code allow removed; host tests red then green
- 2026-12-23T19:04Z done step 9: run waits on cap: all checks passed / cap: FAIL via new qemu::wait_for_any/run_one_any; image::verdict also requires banner marker; 6 new unit tests
- 2026-12-23T19:05Z done step 10 boot evidence at acbdce6: cargo xtask run --arch x86_64/aarch64/riscv64 each exit 0, marker 'cap: all checks passed' seen; all nine 'cap: <op> -> <result>' lines printed on each (target/run/<arch>.log), after the banner
- 2026-12-23T19:05Z done step 10 deliberate failure at acbdce6 (throwaway edit: demo step 6 expected carved 0x401 not 0x400): run --arch x86_64, aarch64, riscv64 each exit 1 with 'cap: FAIL' in the log; file restored, git diff empty
- 2026-12-23T19:06Z decision R15 Retype vs derive (seL4 Reference Manual v17.0.0, 30 Oct 2026, publisher PDF, 10.3.9.1). Kept: DeleteFirst->SlotOccupied; NotEnoughMemory->OutsideSource (range not in unused space). Not applicable (no CSpace tree/depth, one kind, no object types): FailedLookup root/node_index/depth, IllegalOperation/InvalidCapability wrong type (our 3 is reserved), InvalidArgument size_bits/device/type, RangeError num_objects (we make one child per call). Dropped: CONFIG_RETYPE_FAN_OUT_LIMIT, a cap on children per call/range; ours is unbounded (spec 4.7, ADR 0012 annotation).
- 2026-12-23T19:06Z decision R15 CNode_Copy vs derive (manual 10.3.1.2, 3.1.5 Table 3.2). Kept: DeleteFirst->SlotOccupied; FailedLookup source empty->StaleReference/BadReference; IllegalOperation cannot derive->MissingRight. Dropped: RevokeFirst: Table 3.2 says an Untyped must not have children to be copied, ours instead allows many disjoint carves and refuses overlap (OutsideSource); this is deliberate (carve, never copy). N/A: depth RangeError, wrong-type _service/src_root.
- 2026-12-23T19:06Z decision R15 CNode_Delete vs delete (manual 10.3.1.3, 3.3). Errors listed: FailedLookup, IllegalOperation, InvalidCapability, RangeError. Kept: FailedLookup->Bad/StaleReference. N/A: wrong-type and depth errors. Added by us: HasChildren (seL4 Delete succeeds with CDT children and destroys the object when the last cap goes); ours refuses, since revoke is not in this chunk. Not compared (unverified here): destruction recursion on last-cap deletion.
- 2026-12-23T19:06Z decision R15 CNode_Revoke (manual 10.3.1.7, 3.3): errors FailedLookup, IllegalOperation, InvalidCapability, RangeError, none new vs Delete; the manual notes Revoke may partially complete in two cases (sec 3.3 text). No revoke exists in this chunk, so nothing is kept or dropped; the partial-completion cases are for the revoke chunk. No follow-up issue opened: the dropped fan-out limit is already an obligation in the ADR 0012 annotation (spec 4.7).
- 2026-12-23T19:07Z decision R15 correction: the Revoke partial-completion note is in manual section 3.2 (Deletion and Revocation), not 3.3 as the Revoke entry above says; 3.3 is the source of the depth/lookup errors only.
- 2026-12-23T19:11Z done step 12: READMEs (abi, kernel, xtask run row), kernel crate doc, spec Done-when ticked; typos clean; full cargo xtask ci exit 0 (after fixing a broken intra-doc link to cfg(test) wait_for_marker left by step 9)
- 2026-12-23T19:15Z done simplify pass: shared checked_end in cap/table.rs (insert_root, derive), doc blank line in demo.rs; ci --quick green
- 2026-12-23T19:17Z done simplify: read image.rs and qemu.rs in full; only change a doc line on run_any_in; ci --quick green
- 2026-12-23T19:21Z done review review-code 0/2/4: round 1 at c78c40b: wait_for_any untested with several markers; ADR index row 0012 still says #182; nits: stale use abi as _, Status in spec §6, boot descriptions say banner only, ADR 0012 pointer placement
- 2026-12-23T19:21Z done review review-security 0/1/0: round 1 at c78c40b: a range without ADDRESS still leaks its base via inspect and via derive's refusal order (interfaces-4); changes spec §4.6, maintainer decides
- 2026-12-23T19:21Z done review review-docs 0/1/3: round 1 at c78c40b: ADR README row 0012; nits: kernel README bounded model claim, spec §6 Status, log entries lack commit hash
- 2026-12-23T19:21Z done review review-spec 0/3/4: round 1 at c78c40b: evidence (Kani, boots, full ci) predates simplify commit c78c40b; Kani/model/--panic log entries lack hashes; nits: spec §3 example pub(crate), boot.rs wrap, watchdog
- 2026-12-23T19:21Z done review review-conditional 0/1/3: round 1 at c78c40b; interfaces and ABI, performance: depth-6 model test is 56 s in debug (plan threshold 60 s); nits: CapRef::new can return SELF, marker string duplicated kernel/xtask, rights bits move to abi with call path
- 2026-12-23T19:34Z decision amendment (maintainer chose fix in chunk, security review): derive takes an offset into the source; Info.base is Option<u64>, Some only with ADDRESS; R17 added; spec §4.6, R4, R7, §6, §8 edited, awaiting approval
- 2026-12-23T19:41Z decision R17: derive takes an offset; Info.base is Option (Some only with ADDRESS); derive checks end > src_len, then base = src_base+offset (checked, only the broken-test variant can fail). Straddling the source's start is no longer expressible; model RANGES are now (offset,len) and 8 faults still rejected at depth<=2.
- 2026-12-23T19:41Z decision Model depth: default run QUICK_DEPTH=5 (22s debug, M4 Pro), depth 6 ignored (full; ~56s debug, 5.2s release); CI's 'cargo xtask test --release --include-ignored' runs it. Depth 4 was 17s.
- 2026-12-23T19:41Z decision CapRef::new returns None for the SELF word; I wrote that test together with the code (no separate failing run). R17 tests also written alongside the API change (compile-fail is the only pre-fix state).
- 2026-12-23T19:46Z done evidence at code commit d50eced: cargo xtask ci exit 0; run --arch x86_64, aarch64, riscv64 exit 0 (10 cap: lines each); run --panic on the same three exit 0; cargo kani -p kernel: VERIFICATION SUCCESSFUL, 2 of 2 covers satisfied, 140 s (10 min wall bound; 4 GiB watchdog not possible, ps blocked); model depth 5 in debug 22 s, depth 6 release 5 s and in CI via --include-ignored
- 2026-12-23T19:46Z decision review round 1 triage: security should-fix (address right) fixed by spec amendment (maintainer chose fix); code should-fix wait_for_any tests, docs/code should-fix ADR index row, conditional should-fix model depth (default 5, depth 6 ignored, run by CI release step), spec S1-S3 (evidence re-run at d50eced). Not fixed nits: ci.yml comment says banner only (.github edit would need a security review; follow-up), rights bits move to abi with the call path (noted for that chunk), Kani watchdog (recorded)
- 2026-12-23T19:49Z decision Added ninth Fault variant DeriveStoresWrongBase (child without ADDRESS stored at base+1); model step now also compares Table::raw_base (test-only) with the model's absolute base. Without the raw compare the fault is caught only at depth 2 via an overlap divergence (inspect hides the base); with it at depth 1. Spec R11 says eight variants.
- 2026-12-23T19:51Z done evidence at code commit 270de2c: cargo xtask ci exit 0 (includes the release --include-ignored model run to depth 6). Kani and the boots were last run at d50eced; the non-test code since then differs only by a doc rewrap and a cfg_attr allow, so they were not re-run
- 2026-12-23T19:51Z done review review-code 0/1/3: round 2 at 26cc87f: earlier two fixed; spec §3 example used absolute bases (fixed); nits: §4.2 SELF, R11 row, doc wrap (fixed)
- 2026-12-23T19:51Z done review review-security 0/0/2: round 2 at 26cc87f: address-right leak fixed, no other base dependence; nits: R11 row, R17 order (fixed)
- 2026-12-23T19:51Z done review review-docs 0/1/3: round 2 at 26cc87f: ADR row fixed; spec §3 example (fixed); nits §4.2, R17 order, §6 history (fixed)
- 2026-12-23T19:51Z done review review-spec 0/2/2: round 2 at 26cc87f: R17, R4, R7 met; §3 example and plan Deviations (fixed); nits R17 order, ci.yml comment (not fixed, deferred)
- 2026-12-23T19:51Z done review review-conditional 0/0/3: round 2 at 26cc87f; interfaces and ABI, performance: depth fix verified; nits: model compared hidden base (ninth variant added), refuses arg name, R11 row (fixed)
- 2026-12-23T19:52Z decision lessons: interfaces-4 edited (hidden value checked against every output and refusal order); specs-12 added (recompile spec examples after a signature amendment; model raw accessor for hidden fields); specs-4 recurred (evidence predated the simplify commit; #53 commented); tooling-28 already covers the perl alarm line, none
- 2026-12-23T19:52Z decision trace: R1 security should-fix (base leak) -> interfaces-4 edited; R1 spec should-fix evidence commit -> recurred: specs-4; R2 §3 example should-fix -> specs-12; R2 spec plan deviations -> none: step exists in plan template; R1 code wait_for_any test and ADR index row -> none: single case, no recurring rule; slow depth-6 model test -> none: CI release step enforces it

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 2
docs = 2
spec = 2
conditional = 2
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 3
nit = 7

[findings.security]
blocker = 0
should_fix = 1
nit = 2

[findings.docs]
blocker = 0
should_fix = 2
nit = 6

[findings.spec]
blocker = 0
should_fix = 5
nit = 6

[findings.conditional]
blocker = 0
should_fix = 1
nit = 6

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 6
ids = ["interfaces-4", "specs-1", "specs-4", "specs-6", "specs-10", "docs-9"]

[simplify]
files = 3
lines = 25

[tokens."builder"."claude-sonnet-5-5"]
input = 288
output = 116183
cache_read = 7313012
cache_create = 666928

[tokens."main"."claude-sonnet-5-5"]
input = 484
output = 128157
cache_read = 23861499
cache_create = 535899

[tokens."review-code"."claude-opus-5-5"]
input = 110
output = 32263
cache_read = 4142243
cache_create = 212568

[tokens."review-conditional"."claude-opus-5-5"]
input = 64
output = 18641
cache_read = 1522453
cache_create = 145931

[tokens."review-docs"."claude-sonnet-5-5"]
input = 42
output = 8760
cache_read = 614235
cache_create = 105600

[tokens."review-security"."claude-opus-5-5"]
input = 68
output = 29180
cache_read = 1314365
cache_create = 211808

[tokens."review-spec"."claude-sonnet-5-5"]
input = 30
output = 12027
cache_read = 499158
cache_create = 115685

[tokens."spec-reader"."claude-opus-5-5"]
input = 12
output = 6912
cache_read = 151778
cache_create = 45823

[tokens."web-fetch"."claude-haiku-5-5"]
input = 14
output = 2882
cache_read = 162610
cache_create = 43091
```
