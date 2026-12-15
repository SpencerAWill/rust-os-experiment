# 022 log: boot x86_64 under QEMU through Limine with serial output and a panic handler

- **Status:** Historical: PR #133 (2026-12-15)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-15 done claimed chunk 022 for #114; #113 was still open after PR #130 merged (`Closes #113` did not fire), closed by hand with the maintainer's go-ahead.
- 2026-12-15 surprise `reference/files/limine.tar.gz` is the source archive: it holds no `BOOTX64.EFI`, and `nasm` is not installed here. Release v12.11.2 lists a `limine-binary.tar.gz` asset (`gh api repos/Limine-Bootloader/Limine/releases/tags/v12.11.2`); not downloaded yet, so its contents are unverified.
- 2026-12-15 decision (maintainer) Limine's UEFI binary comes from the pinned `limine-binary` release, checked against a sha256 in a manifest entry; no source build, no `nasm`.
- 2026-12-15 decision (maintainer) the FAT volume is a QEMU `fat:` directory staged under `target/run/`, read-only; if EDK2 or Limine rejects it the chunk records that and stops to ask before switching tool.
- 2026-12-15 surprise chunk 020 §4.5 forbids `-drive` and `-device` for the guest; x86_64 needs pflash and a drive, so the spec amends §4.5 for x86_64 only (a read-only staged directory, nothing else shared).
- 2026-12-15 decision (main session's call) the Limine protocol is written by hand from `PROTOCOL.md`, no crate (ADR 0011 admits none for M2; ADR 0001 forbids copying `limine.h`).
- 2026-12-15 done lessons: xtask/src/**, crates/kernel-image/**, crates/hw/**, reference/**, docs/adr/**, docs/chunks/** -> xtask-14, xtask-15, xtask-10, xtask-3, xtask-4, xtask-5, xtask-6, xtask-8, xtask-13, specs-9, specs-6, specs-1, specs-2, specs-4, docs-8, docs-4, docs-2
- 2026-12-15 decision (main session's call, from PROTOCOL.md "Base Revisions" and "x86-64" entry state) this image requests only base revision 6 and reads no response: COM1 is port I/O and `image at` comes from a linker symbol. So the response walk is not written here; the spec settles only where it will live (`kernel-image::entry`).

- **decision** (main session's calls, grill cold read): `fat:<dir>` without `rw:` is already read-only (vvfat parses only `:rw:`), so no `rw=off`; `.limine_requests` sits in the RW segment as an `UnsafeCell` wrapper; the stale `report.rs` banner doc comment ("eight" digits) is updated in the plan.
- **surprise**: sandbox allows only `github.com`; the release asset redirects to `release-assets.githubusercontent.com`, denied. `fetch-limine` cannot run sandboxed; asked the maintainer.

- **decision** (maintainer): `fetch-limine` is run by the maintainer outside the sandbox (`! cargo xtask fetch-limine`); no settings change; maintainer supplies the SHA-256 before the plan.

- **decision** (maintainer measured): sha256 of `limine-binary.tar.gz` v12.11.2 is `d799cc87cf633ee25911a6c521b57700c01046443e5bc63e7e58fd84f21f2d4f` (trust on first use).

- **decision** (maintainer): spec approved 2026-12-15.

- 2026-12-15 plan written; no new lessons beyond the stage 1 list.
- 2026-12-15 done step 4, measured boots on commit c87fff9 (QEMU 11.1.3, EDK2 `edk2-x86_64-code.fd` 11.1.3 bundle, Limine v12.11.2 `BOOTX64.EFI`, 405504 bytes). `fetch-limine` was run by the maintainer (`! cargo xtask fetch-limine`, output `ok .../target/limine/BOOTX64.EFI`); `shasum -a 256 target/limine/limine-binary.tar.gz` printed `d799cc87cf633ee25911a6c521b57700c01046443e5bc63e7e58fd84f21f2d4f` (equals the pin); `tar -tzf` lists the member `limine-binary/BOOTX64.EFI`.
- 2026-12-15 surprise first x86_64 run (commit d17af63) exited 1 before the guest started: `qemu-system-x86_64: Block node is read-only`. Probed by hand (QEMU alone, killed after 10 to 25 s, files under `target/` only): `fat:<dir>` default or `if=ide,readonly=on` fails the same way (ide-hd cannot be read-only); `if=virtio` without `readonly=on` fails; `media=cdrom` starts, but EDK2 then lists only BLK0/BLK1 (an `HD(1,MBR,...)` partition) and no FS mapping, "failed to load Boot0001 UEFI QEMU DVD-ROM", falls to the EDK2 shell; `if=none,id=x,readonly=on` starts but attaches nothing; `if=virtio,readonly=on` boots Limine to the kernel banner. Spec §4.1 amended; `qemu_args` fixed in c87fff9.
- 2026-12-15 decision (answers ADR 0005 decision 8) EDK2 reads a QEMU `fat:` directory (vvfat, no `rw:`) and finds `\EFI\BOOT\BOOTX64.EFI` on it when it is attached as `-drive format=raw,if=virtio,readonly=on,file=fat:<dir>`; no `hdiutil`, `newfs_msdos` or `mtools` needed. The measured limit: the drive has to be virtio (or another interface that supports read-only), not the default IDE disk.
- 2026-12-15 decision (answers ADR 0005 decision 9) Limine v12.11.2 boots here: from EDK2 it read `/EFI/BOOT/limine.conf`, loaded `boot():/kernel`, accepted base revision 6 (the image printed its banner rather than `unsupported Limine base revision`), and entered the image at its link address.
- 2026-12-15 done R1/R2/R10 on c87fff9, each `cargo xtask run` exit 0, log lines read from `target/run/<arch>.log` with control characters escaped: x86_64 `kernel-image: x86_64 booted, hart 0, image at 0xffffffff80200000`; x86_64 `--panic` also `panicked at crates/kernel-image/src/boot.rs:28:5: deliberate`; riscv64 `... image at 0x80200000` and the same panic line; aarch64 `... image at 0x40200000` and the same panic line. EDK2's and Limine's own output (terminal escapes, `limine: Loading executable \`boot():/kernel\`...`) shares the x86_64 serial stream; the marker is the end of the banner line (nothing is printed after the address), so xtask-14 holds without a change to `wait_for_marker`.
- 2026-12-15 done R5 layout of `target/x86_64-unknown-none/debug/kernel-image` on c87fff9, `llvm-readobj --elf-output-style=GNU -lhS` (toolchain's `llvm-readobj`): Type EXEC, entry `0xffffffff80200000` (= `_start` = `__image_start`); LOAD 0x...200000 R E (filesz 0x268f), LOAD 0x...203000 R (0x9ea), LOAD 0x...204000 RW (filesz 0x170, memsz 0x4170); no W+X segment; no `.dynamic` or `relocation-section` section (count 0); `.limine_requests` is 0x18 bytes at `...204000`, flags WA, inside the RW segment. `.bss` has size 0 (no static lands in it; the image has no static that exists only for a test), so the stub's `.bss` clear is not exercised on this image. The physical address Limine chose is not read (no Executable Address request).
- 2026-12-15 done R7 FP search on the same ELF: `llvm-objdump -d --no-show-raw-insn <elf> | sed 's/<[^>]*>//g' | grep -ciE '\b(xmm|ymm|zmm|st\([0-7]\)|fld|fst|fadd|fmul|movaps|movups|movss|movsd|movdqa|movdqu|pxor|addss|addsd|cvt)\w*'` printed 0 (symbols stripped first, so a symbol name such as `...numm13...` cannot match).
- 2026-12-15 done step 5: documents (READMEs, ADR 0005 decisions 6 to 9 and the Consequences bullet, ADR 0010's open row, chunk 020 §4.5 amendment note, CHANGELOG); full `cargo xtask ci` exit 0 after adding `THR`/`THRE` to `_typos.toml` and rewording three log phrases the typo check flagged.
- 2026-12-15 done step 1 (xtask run row, staging, args): `Boot { Kernel, LimineUefi }` in `RunFacts`; `load_address` is now `u64`; `stage_volume`, `require_limine`, `find_firmware` (shared with doctor's `-L help` search); `cargo xtask test` 546 passed, `ci --quick` exit 0.
- 2026-12-15 decision (builder) `limine.conf` text is `timeout: 0`, blank line, `/kernel`, then `protocol: limine` and `path: boot():/kernel` indented 4 spaces; spec 4.3 gives no byte-exact text, so the test pins this one (amend if the run rejects it).
- 2026-12-15 decision (builder) marker width follows the address (18 characters with `0x` above `u32::MAX`, else 10); `run_facts` keeps its `Option` under `#[expect(clippy::unnecessary_wraps)]` since all three rows exist now.
- 2026-12-15 surprise `crates/kernel-image/link/x86_64.ld` placeholder (`. = 0xffffffff80200000;` only) created so the load-address test passes; step 3 replaces it.
- 2026-12-15 lesson? `wait_for_marker` (qemu.rs) was not changed: whether it matches at a line end (xtask-14) is unverified here and matters for firmware output; check in step 4.
- 2026-12-15 done step 2 (`fetch-limine`, builder): `xtask/src/limine.rs` (`fetch(dir, url, sha, download)` with `refs::place`, `curl_args`, now `pub(crate) digest_of`); member path found by `tar -tzf`, exactly one file named `BOOTX64.EFI`, extracted alone with `tar -xzf -C extract -- <member>` into a fresh dir, refused if not a regular file; no download run. 15 new tests; `cargo xtask test` and `ci --quick` exit 0.
- 2026-12-15 decision (builder) `limine.rs` has its own 10-line `escape` (same as `image::escape_control`) because image.rs was outside the step's files; merge later if wanted.
- 2026-12-15 lesson? a "no other code path calls X" grep test must cut the source at `#[cfg(test)]\nmod tests`, not the first `#[cfg(test)]` (main.rs has an earlier one on `repo_root`).
- 2026-12-15 done step 3 (image, builder, uncommitted): real `x86_64.ld` (3 PT_LOAD: R E, R, RW; `.limine_requests` KEEP in the RW segment; `.got` folded into `.data`), `entry.rs` stub + `BASE_REVISION` tag (UnsafeCell wrapper) + `base_revision_supported`, `hw::x86_64` COM1 (`Uart`, `wait_for_interrupt`), `boot.rs`/`panic.rs` without cfg guards, `kmain` parks after "unsupported Limine base revision", `boot-panic` comment, `report::banner` doc + a 64-bit address test. `build` exit 0 on x86_64, aarch64, riscv64; `check-unsafe` 0 problems; `ci --quick` exit 0; clippy -D warnings on all three bare-metal triples clean.
- 2026-12-15 surprise `cargo xtask build --arch x86_64` currently produces a `DYN` ELF with `.dynamic`/`relocation-section` (rustc 1.100.0's `x86_64-unknown-none` is static-PIE by default), violating R5. Building by hand with `cargo rustc ... -- -C link-arg=-T<ld> -C relocation-model=static` (separate target dir under $TMPDIR) gives `EXEC`, entry 0xffffffff80200000, no PT_DYNAMIC. The fix is a `-C relocation-model=static` pair in `build_args` for x86_64 only (xtask/src/image.rs, outside step 3's files; main session or a step-4 fix).
- 2026-12-15 decision the poll bound is `kernel::poll::poll_until` (host-tested already, as aarch64 does); `hw::x86_64` is not host-compiled (`target_os = "none"` gate), so the `LSR` bit test has no host test.
- 2026-12-15 surprise `.bss` is empty (size 0) in the x86_64 image (no static in it); `rep stosq` runs with count 0. `.stack` is NOLOAD 16 KiB in the RW segment (file size 0x170, memory size 0x4170). FP search (`llvm-objdump -d --no-show-raw-insn | grep -E -i 'xmm|ymm|zmm|st\(|mm[0-7]|fld|fst|movaps|movups|movdqa|movss|movsd|addss|pxor|cvt'`) on the hand-built static ELF: 0 matches.
- 2026-12-15 lesson? `llvm-readobj`/`llvm-objdump` are not on PATH; they are in `~/.rustup/toolchains/<tc>/lib/rustlib/<host>/bin/`.
- 2026-12-15 done PIE fix (builder): `build_args` adds `-C relocation-model=static` for x86_64 only (xtask/src/image.rs, test `only_x86_64_is_linked_static_not_pie`, seen failing with left 0 right 1). `cargo xtask build --arch x86_64` now gives EXEC, entry 0xffffffff80200000, 3 LOAD (R E, R, RW), no PT_DYNAMIC/.dynamic/relocation-section; `.got` (0x158 inside `.data`) remains. FP search on instruction text only (symbols stripped with `sed 's/<[^>]*>//g'`): 0. A first grep over whole lines gave 3 false hits, all the substring `mm1` in the symbol name `...numm13unchecked_add...`.

- 2026-12-15 done review round 1 fixes (6a74604, 5744ce4): `fetch-limine` refuses a symlinked `target` or `target/limine`; `marker()` uses the banner's `{:#010x}`; `require_limine` also checks the archive digest and escapes the path; `qemu_args` refuses `,` and `:` in drive paths; `entry.rs` comments follow PROTOCOL.md for base revision 5 and up.
- 2026-12-15 surprise the guard test `no_other_command_reaches_fetch_limine` grepped `limine::` in `image.rs`, which the pin check needs; the builder aliased the module to get past it. Replaced by a plain import and a guard on `limine::run`/`limine::fetch` only.
- 2026-12-15 done on 5744ce4 (code identical to 6a74604): full `cargo xtask ci` exit 0 (563 and 568 tests passed); `cargo xtask run --arch <arch>` and `--panic` exit 0 on x86_64, aarch64 and riscv64 (markers `image at 0xffffffff80200000`, `image at 0x40200000`, `image at 0x80200000`, `: deliberate`).
- 2026-12-15 lesson? a command run outside the sandbox (`! cargo xtask ...`) refuses a symlink at every directory on its write path, not only the final file name; a README row for a command is updated in the same commit as its behaviour; a success marker is built with the same format spec as the print it matches.

- 2026-12-15 decision review triage, round 1 (code, security, docs, spec, conditional): no blocker. Fixed: the symlink should-fix, the stale `run` row, the marker format, the pin check, `,`/`:` in drive paths, comment and README nits. Not fixed: the xtask-14 note that `wait_for_marker` matches a substring (argued in the log, the banner ends the line); a third copy of the escape in `xtask/src/spike/compile.rs` (outside this diff).
- 2026-12-15 decision review round 2: the code reviewer's should-fix (the guard test narrowed to `limine::run`/`limine::fetch` let a brace import or rename through) fixed in 5285c08 with a broad `limine::` filter exempting one line, plus a test of the pin's success path and a test tying the marker to `report.rs`. Security round 2 closed the symlink should-fix; two nits left unfixed, for the PR: (1) a symlink swapped in between `target_dir`'s check and `fetch`'s writes needs a hostile process racing a command the maintainer runs once, and a full fix needs directory-handle operations (ADR 0011); (2) `require_limine` checks the archive's digest, not the staged `BOOTX64.EFI`, so it detects a stale pin only.
- 2026-12-15 done on 5285c08: full `cargo xtask ci` exit 0 (566 and 571 tests passed); `cargo xtask run --arch <arch>` and `--panic` exit 0 on all three architectures.

- 2026-12-15 decision review rounds 3 to 6 (code only, the guard test `no_other_command_reaches_fetch_limine`): each round found another way a text grep misses a route to `fetch-limine` (a module rename, a fixed file list, the `FetchLimine` variant, the `"fetch-limine"` string name). Fixed in 36e53ad, 4e13ba8f8d6f2557e4a7648b417589e459c49933 and 2b1e9f6. After the fifth round the maintainer chose "one more fix, then accept". The sixth reviewer found no blocker or should-fix. Accepted limit (nit): a shell command in one string (`sh -c "cargo xtask fetch-limine"`) is not flagged, nor are raw strings, block comments, `'"'` literals or `concat!`; listed in the guard's doc comment and the PR's follow-ups.
- 2026-12-15 done on 2b1e9f6 (the final code commit): full `cargo xtask ci` exit 0 (566 and 571 tests passed); `cargo xtask run --arch <arch>` and `--panic` exit 0 on x86_64, aarch64 and riscv64. Earlier entries naming 5744ce4 or 5285c08 ran on code before the guard-only commits (36e53ad, 4e13ba8f8d6f2557e4a7648b417589e459c49933, 2b1e9f6, which change only the test module in `xtask/src/main.rs`).
- 2026-12-15 lesson? a source-grep guard for "X is reached only through its subcommand" covers every name that leads to X (the module path in every spelling, the dispatcher variant, the string name) and scans every file by walking the directory, not a fixed list; its exempt lines are exact per file and counted once. (Recurrence of xtask-8.)

- 2026-12-15 done reviews (results for the PR): `review-code` (6 rounds): no blocker; 5 should-fix, all in the R4 guard test or its tests, fixed; `review-security` (2): one should-fix (symlinked `target/limine`), fixed; two nits left (a check-to-use race; the pin check covers the archive, not the staged binary); `review-docs` (2): 3 should-fix (stale `run` row, README and log lagging the fixes), fixed; `review-spec` (1): all of R1 to R11 met, two claims argued not tested (xtask-14, `ci` after simplify; the latter re-run); `review-conditional` (1; interfaces and ABI, architecture portability; concurrency and performance n/a): 3 nits fixed; `review-sources` n/a (build chunk); trial replays n/a: the diff touches no skill and no trial's `**Reads:**` path.

- 2026-12-15 decision stage 6, lesson? lines: xtask-8 edited and recurred 022 (the R4 grep guard, five rounds); xtask-15 edited and recurred 022 (marker format against the banner); tooling-17 edited and recurred 022 (symlink on the write path of an unsandboxed command); specs-4 recurred 022 (evidence re-stated after a simplify commit; its `*Not enforced:*` follow-up #53 gets a comment); docs-9 added (a README row and the spec amendment follow a behaviour fix in the same commit). Dropped: `llvm-readobj` not on PATH (a local machine fact, not likely to recur: the check is in `cargo xtask doctor`'s reach), `cargo rustc -- -C <flag>` (documented in xtask-14's neighbour code comment), the `#[cfg(test)]` cut (folded into xtask-8), a third escape copy in `spike/compile.rs` (follow-up issue), xtask-14 marker match (unverified, follow-up).
- 2026-12-15 decision stage 6, findings traced: R4 guard rounds 1 to 5 -> recurred xtask-8; symlinked `target/limine` (security) -> recurred tooling-17; stale `run` row and README/log lag (docs) -> docs-9; marker format drift -> recurred xtask-15; evidence after simplify -> recurred specs-4; none other: the comma/colon drive path and the archive digest check were new points, found once, covered by tests.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 6
security = 2
docs = 2
spec = 1
conditional = 1
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 5
nit = 11

[findings.security]
blocker = 0
should_fix = 1
nit = 4

[findings.docs]
blocker = 0
should_fix = 3
nit = 5

[findings.spec]
blocker = 0
should_fix = 0
nit = 2

[findings.conditional]
blocker = 0
should_fix = 0
nit = 3

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 5
ids = ["xtask-6", "xtask-8", "xtask-10", "xtask-14", "xtask-15"]

[simplify]
files = 2
lines = 22

[tokens."builder"."claude-sonnet-5-5"]
input = 254
output = 91910
cache_read = 6442637
cache_create = 478417

[tokens."lessons-researcher"."claude-haiku-5-5"]
input = 14
output = 6904
cache_read = 106292
cache_create = 25579

[tokens."main"."claude-sonnet-5-5"]
input = 428
output = 117609
cache_read = 18681196
cache_create = 540914

[tokens."review-code"."claude-opus-5-5"]
input = 160
output = 58628
cache_read = 2870097
cache_create = 275700

[tokens."review-conditional"."claude-opus-5-5"]
input = 24
output = 9197
cache_read = 449763
cache_create = 78098

[tokens."review-docs"."claude-sonnet-5-5"]
input = 38
output = 10498
cache_read = 446814
cache_create = 110631

[tokens."review-security"."claude-opus-5-5"]
input = 46
output = 19089
cache_read = 805324
cache_create = 109488

[tokens."review-spec"."claude-sonnet-5-5"]
input = 30
output = 6362
cache_read = 606123
cache_create = 67427

[tokens."spec-reader"."claude-opus-5-5"]
input = 16
output = 8739
cache_read = 235640
cache_create = 50852
```
