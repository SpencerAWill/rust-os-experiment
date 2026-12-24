# 033 log: Frame allocator and x86_64 page tables with user pages

- **Status:** Historical: PR #212 (2026-12-24)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-23T22:57Z decision arena: linker-reserved region in the image, physical base from one Limine Executable Address request; no HHDM, no memory map (maintainer, 2026-12-23)
- 2026-12-23T22:58Z decision test hook: boot-paging feature + cargo xtask run --paging (mirror of --fault), own CI step; normal boots stay on Limine's tables (maintainer, not the recommended always-on option)
- 2026-12-23T22:58Z decision user page refused in the upper half (bit 47 set / >= 0x0000_8000_0000_0000); arena 1 MiB = 256 frames in .bss (maintainer, 2026-12-23)
- 2026-12-23T23:00Z done lessons: crates/kernel/** crates/hw/** crates/kernel-image/** xtask/src/image.rs docs/chunks/** -> kernel-2, kernel-3, specs-3, specs-9, specs-10, specs-11, xtask-14, xtask-15
- 2026-12-23T23:00Z decision tier: full, touches unsafe in hw and entry (conditions fail)
- 2026-12-23T23:02Z decision grill cold read: calls by main session: check order = section 4.4 list with R4 aligned and a two-fault test; boot refusal call uses readable perms; arena static and Limine request in every image, allocator only under boot-paging; .arena after .stack, __data_start before .limine_requests; map does not flush, boot calls invlpg; error types impl Display and Error; contiguity checked in plan step 1
- 2026-12-24T04:07Z decision spec approved by the maintainer, 2026-12-23
- 2026-12-24T04:08Z decision plan: 11 steps; runner (step 8) before the boot sequence (step 9) so the sequence has a real test; step 1 reads Limine and SDM facts via web-fetch
- 2026-12-24T04:11Z done step1 fact: Limine Executable Address request id {0xc7b1dd30df4c8b88,0x0a82e883a194f07b,0x71ba76863cc55f63,0xb2644a48c516a487}; request {id[4],revision,response}; response {revision,physical_base,virtual_base}; no base-revision requirement stated. Source: limine-protocol trunk PROTOCOL.md 'Executable Address Feature' (the v12.11.2 tag of limine has no PROTOCOL.md; spec moved to Limine-Bootloader/limine-protocol, no tags, so trunk, not pinned to rev 6 by tag)
- 2026-12-24T04:11Z done step1 fact: x86-64 entry state (PROTOCOL.md trunk 'Machine State at Entry/x86-64'): CR0 PE,ET,WP,PG set; CR4.PAE set, LA57 only if requested (default 4-level); EFER LME,LMA,NX(if available) set; rev>=5 clears all other cr0/cr4/EFER bits so CR4.SMAP/SMEP are 0 (inferred; page never names SMAP). Consequence: WP and NXE already on, so enable_nx_and_wp is not needed (spec 4.2 keeps it only if unset): drop it from step 7/9
- 2026-12-24T04:11Z done step1 fact: image is 'guaranteed to be physically contiguous', mapped via 'a single uniform offset', supervisor, PF_X/PF_W perms (PROTOCOL.md trunk 'Memory Layout at Entry'); formula phys(v)=v-virtual_base+physical_base holds incl. NOLOAD .arena (inferred: .arena lies in the image's span). HHDM at rev 6 covers usable/reclaimable/exec+modules/framebuffer/reserved-mapped/ACPI (inferred); the base-rev-6 list has no x86-64 change
- 2026-12-24T04:11Z done step1 fact: 4-level entry bits from Intel SDM (reference/text/intel-sdm.txt, vol 3A ch 5 'Paging', Tables 5-15..5-20, not ch 4 as the spec says): bit0 P, bit1 R/W, bit2 U/S, bit63 XD (reserved 0 unless EFER.NXE=1), address bits M-1:12, bits 51:M reserved; PTE table 5-20. QEMU CPU is qemu64 (xtask/src/targets.rs:113)
- 2026-12-24T04:11Z done step1 fact: kmain touches no Limine-mapped address after the switch except the response, read first (spec 4.2); not re-audited line by line, step 9 must read both values before load_cr3. Nothing contradicts the spec; two corrections: SDM chapter is 5, enable_nx_and_wp dropped
- 2026-12-24T04:15Z decision step2: Allocator::new also returns BadBase when base + FRAMES*4096 overflows u64 (builder's addition; keeps address arithmetic total); error type for new is NewError
- 2026-12-24T04:15Z done step2: frame allocator in kernel::mem::frame, 8 new tests, test/clippy/build x3 pass
- 2026-12-24T04:20Z decision step 3: faults live in model.rs wrappers around the real alloc/free, so production frame code has no test hooks; frame.rs moved to frame/mod.rs. 'cargo xtask kani' does not exist: used 'cargo kani -p kernel' (3 harnesses OK).
- 2026-12-24T04:20Z done step 3: frame model (16 states, depth 8, 7 faults rejected) and 2 Kani harnesses pass; test, clippy ok
- 2026-12-24T04:27Z done step 4: paging.rs (Perms, TableMemory, Mapper new/map/translate, full MapError with all checks in spec order); 5 tests; fail-first with translate stubbed to None; test/clippy/build x3 pass
- 2026-12-24T04:27Z surprise cargo fmt -p kernel also reformatted mem/frame/kani.rs and model.rs (unformatted in HEAD); left in the tree
- 2026-12-24T04:30Z done step 5: nine MapError tests + first_failing_check_wins in paging.rs; map unchanged; revert-check (swap Unreadable/WriteExecute) fails first_failing_check_wins; 6 other mutations each fail their test
- 2026-12-24T04:31Z done step5 revert-check: swapping Unreadable and WriteExecute in map fails only first_failing_check_wins (left Err(WriteExecute), right Err(Unreadable)); 6 other mutations each fail their own test; not mutated: refuses_write_execute, refuses_misaligned_virt, bad_table_when_the_accessor_refuses; pairwise order of other checks untested (R4 asks one two-fault test)
- 2026-12-24T04:33Z done step 6: .arena (NOBITS, 0x100000, in all 3 ELFs, before: absent), x86_64 __text/__rodata/__data_start symbols, Limine exec-address request + executable_address(), boot-paging feature; run x3, check-unsafe, ci --quick pass
- 2026-12-24T04:33Z decision step 6: .arena static is plain link_section .arena zero-init; ld NOLOAD makes it SHT_NOBITS, x86 data segment memsz 1101824 vs filesz 2440; __*_start/_end placed inside the output sections (after ALIGN)
- 2026-12-24T04:34Z done step 7: hw::x86_64 load_cr3, invlpg, ArenaTables (new unsafe(virt_base, phys_base, len) -> Option); no enable_nx_and_wp; build x3, clippy, check-unsafe, test pass; arithmetic not host-testable (target_os none)
- 2026-12-24T04:38Z decision paging runner lines (match spec 033 sec 3, constants PAGING_* in xtask/src/image.rs): 'mm: tables switched cr3=0x<a>', 'mm: user page 0x<v> -> 0x<p> read back 0x<value>', 'mm: refused 0x<v> UpperHalf', 'mm: all checks passed', 'mm: FAIL <what>'; all addresses and the value printed {:#018x} (18 chars); verdict checks them as whole lines in that order after 'cap: all checks passed'; value 0xa5a5a5a5a5a5a5a5
- 2026-12-24T04:38Z decision paging wait markers: 'mm: all checks passed\n', 'mm: FAIL', 'trap: stopped\n', plus 'trap: nested\n' (not in spec 4.7, added as the Normal mode has it; else a nested trap runs to the deadline). MMU-off refusal text is RunFacts.paging_refusal in targets.rs; --paging is refused in parse_flags for aarch64/riscv64
- 2026-12-24T04:42Z decision step 9: boot-paging is a silent no-op on aarch64/riscv64, not compile_error!: CI lints --all-features on all three targets (runner refuses --paging there). Unsafe accessors in entry: image_layout, arena_tables, write_arena_word, read_test_page, switch_tables; trap statics are in .data/.bss inside __data_start..__image_end, no link change needed
- 2026-12-24T04:42Z done step 9: boot-paging sequence in boot.rs; --paging passes on x86_64 (cr3 0x9a61000); plain x3, --fault, --panic unchanged; ci --quick, check-unsafe pass
- 2026-12-24T04:43Z done step9: run --arch x86_64 --paging passes on HEAD ced50a7 plus step 9 changes (re-run by main session): mm: arena phys=0x0000000009a60000 frames=256 / tables switched cr3=0x0000000009a60000 / user page 0x40000000 -> 0x9a64000 read back 0xa5a5a5a5a5a5a5a5 / refused 0xffff800000000000 UpperHalf / all checks passed; plain x86_64 run prints no mm: line
- 2026-12-24T04:46Z done step11 (HEAD 278e007): run --arch x86_64 --paging exit 0, log: arena phys=0x9a60000 frames=256, tables switched cr3=0x9a60000, user page 0x40000000 -> 0x9a64000 read back 0xa5a5a5a5a5a5a5a5, refused 0xffff800000000000 UpperHalf, all checks passed (R6, R7)
- 2026-12-24T04:46Z done step11 (HEAD 278e007): x86_64 ELF program headers via llvm-readobj -l: flags 0x5 (R+X), 0x4 (R), 0x6 (RW); no W+X segment (R6)
- 2026-12-24T04:46Z done step11 (HEAD 278e007): run, run --panic, run --fault on x86_64, aarch64, riscv64: all nine exit 0; x86_64 plain log has 0 mm: lines (R8)
- 2026-12-24T04:46Z done step11 (HEAD 278e007): .arena SHT_NOBITS size 1048576 in x86_64, aarch64 and riscv64 ELFs (llvm-readobj -S); crates/hw aarch64.rs and riscv64.rs unchanged since the spec commit, so no MMU enable there (R9)
- 2026-12-24T04:46Z done step11 (HEAD 278e007): patched fixture: runner expecting 0xa5a5a5a5a5a5a5a4 against the real image fails, exit 1; restored runner passes, exit 0 (R11, specs-10)
- 2026-12-24T04:46Z done step11 (HEAD 278e007): cargo kani -p kernel exit 0: 3 successfully verified harnesses, 0 failures (R3)
- 2026-12-24T04:47Z decision rewrote the unpushed chunk commits to reword one invalid commit type (style -> test); the step 11 lines naming HEAD 278e007 ran on the identical tree now at 2c90bd7 (tree diff to the old head is empty)
- 2026-12-24T05:20Z decision Simplify pass: writeln! and FRAME_SIZE reuse in boot.rs/hw; --paging QEMU boot passes after it
- 2026-12-24T05:26Z decision review triage: fixing phys range (PhysOutOfRange, maintainer chose), translate non-canonical, safe-fn soundness in entry.rs, ArenaTables contract, fail marker, stale docs; not fixing intermediate U bits (spec says permissive, amended), Mapper::new root alloc (spec API), ARENA_SIZE literal (clippy cast)
- 2026-12-24T05:33Z decision review round 1 fixes: PhysOutOfRange (maintainer choice), translate non-canonical, entry fns check own args (255 allocator frames + 1 data frame), mm: stopped marker, docs; full ci, kani (3 harnesses) and x86_64 plain/panic/fault/paging runs pass at 3ae2b08
- 2026-12-24T05:36Z done re-verified at 3ae2b08 (docs-only commits since): aarch64 and riscv64 plain/--panic/--fault boots exit 0; .arena is SHT_NOBITS 1048576 in the x86_64, aarch64 and riscv64imac ELFs; x86_64 segments R+X (0x5), R (0x4), RW (0x6), no W+X; --paging printed frames=255 and passed
- 2026-12-24T05:40Z decision ActiveTables wrapper (entry.rs) owns the mapper after switch_tables(mapper by value); exposes root/map/translate/alloc_frame/read_test_page only. arena_tables() takes no argument, derives arena_phys from executable_address()+arena_start, returns (tables, phys). executable_address returns None once ACTIVE_ROOT != 0.
- 2026-12-24T05:40Z lesson? A safe wrapper that hands out &mut to a live-table owner (memory()/allocator_mut()) defeats the unsafe contract of load_cr3: after the switch, move the owner into a narrow type instead of keeping &mut.
- 2026-12-24T06:26Z decision Pre-switch hole: entry::image_tables builds allocator+mapper (Mapper::new now allocates its own root) and maps the image; boot.rs holds only ImageTables, then ActiveTables. Mapper::memory/allocator_mut are cfg(test); alloc_frame added; Allocator::is_allocated added; translate checks allocated table frames and ANDs W/U, ORs NX over all levels.
- 2026-12-24T06:26Z lesson? A safe wrapper only closes a hole if the type it wraps is never handed out first: build the inner object inside the unsafe-owning module, and make its constructor allocate its own invariants (root frame) rather than accept them.
- 2026-12-24T06:30Z decision round 3 fixes (maintainer chose full fix): image_tables() in entry, Mapper::new allocates its root, translate checks allocated frames and ANDs W/U ORs NX; ci, kani (3 harnesses) pass
- 2026-12-24T06:43Z decision round 4 fixes: ActiveTables::map refuses the arena table frames, NoExecutableAddress, Fault/FAULTS from one macro, HUGE and is_allocated tests; ci, kani, 4 x86_64 boots pass
- 2026-12-24T06:51Z done review review-security 1/2/1: round 3 (41b4dde..): safe boot.rs held a raw Mapper (blocker, fixed by image_tables); SAFETY wording overstated (should-fix)
- 2026-12-24T06:51Z done review review-code 0/1/5: round 3: every_fault_is_listed not exhaustive; wording nits
- 2026-12-24T06:51Z done review review-security 0/2/1: round 3b (916c6c8): ActiveTables::map could map live table frames; spec 4.5 stale; arena_tables visibility
- 2026-12-24T06:51Z done review review-code 0/3/3: round 3b: FAULTS assert vacuous; NoExecutableAddress regression; spec 4.5 stale; HUGE and is_allocated untested
- 2026-12-24T06:51Z done review review-security 0/1/1: round 4 (e3f1a0a): clean; spec 3/4.6 lacked TableFrame lines (fixed); user mapping of kernel image frames is a #197 follow-up
- 2026-12-24T06:51Z done review review-code 0/1/4: round 4: NX translate test could not fail (fixed with mutation check); comments and docs nits
- 2026-12-24T06:51Z decision review counts for rounds 1 and 2 (review-code, review-security, review-docs, review-spec, review-conditional) were not written down when they came in; the lines above are rounds 3 to 4 only. Findings traced: kernel-2, kernel-3, specs-7, xtask-6 covered
- 2026-12-24T06:52Z decision lessons: both lesson? lines (safe wrapper over CPU-state write) -> added kernel-4; reviewer lesson? on vacuous count assertion -> added kernel-5 (xtask-6 is scoped to xtask/src, so a kernel bullet)
- 2026-12-24T06:52Z decision trace: blocker safe boot.rs held a raw Mapper -> kernel-4 added; should-fix unchecked arena_tables arg, memory()/allocator_mut() reachable, table-frame map, wrapper checks -> kernel-4; should-fix every_fault_is_listed / FAULTS assert / NX test cannot fail -> kernel-5 (xtask-6 covers xtask only; recurrence not claimed); should-fix spec 4.5 / 3 / 4.6 stale after a fix -> none: specs-7 is enforced by review-spec and the reviewers caught it; should-fix NoExecutableAddress regression, translate non-canonical, PhysOutOfRange -> none: spec-silent edge cases, fixed with tests; kernel-2 and kernel-3 followed

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 5
security = 5
docs = 2
spec = 2
conditional = 1
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 5
nit = 12

[findings.security]
blocker = 1
should_fix = 5
nit = 3

[findings.docs]
blocker = 0
should_fix = 0
nit = 0

[findings.spec]
blocker = 0
should_fix = 0
nit = 0

[findings.conditional]
blocker = 0
should_fix = 0
nit = 0

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 4
ids = ["specs-7", "xtask-6"]

[simplify]
files = 2
lines = 35

[tokens."builder"."claude-sonnet-5-5"]
input = 380
output = 142310
cache_read = 10002173
cache_create = 836434

[tokens."main"."claude-sonnet-5-5"]
input = 528
output = 133504
cache_read = 24088298
cache_create = 631885

[tokens."review-code"."claude-opus-5-5"]
input = 270
output = 86526
cache_read = 7596912
cache_create = 423843

[tokens."review-conditional"."claude-opus-5-5"]
input = 30
output = 10497
cache_read = 800440
cache_create = 83974

[tokens."review-docs"."claude-sonnet-5-5"]
input = 30
output = 7278
cache_read = 309860
cache_create = 89451

[tokens."review-security"."claude-opus-5-5"]
input = 110
output = 53458
cache_read = 1958606
cache_create = 290589

[tokens."review-spec"."claude-sonnet-5-5"]
input = 26
output = 9730
cache_read = 331042
cache_create = 90214

[tokens."spec-reader"."claude-opus-5-5"]
input = 12
output = 7790
cache_read = 108465
cache_create = 31575

[tokens."web-fetch"."claude-haiku-5-5"]
input = 28
output = 15915
cache_read = 151613
cache_create = 95918
```
