# <NNN> log: <title>

- **Status:** Template (2026-12-05). Copied into the chunk folder when the chunk is claimed (`/chunk next`). Log statuses: `Living (date)` while the chunk is open, `Historical: PR #n (date)` at close-out.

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

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 0
security = 0
docs = 0
spec = 0
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 0
nit = 0

[findings.security]
blocker = 0
should_fix = 0
nit = 0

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
count = 0
ids = []

[simplify]
files = 0
lines = 0
```
- 2026-12-15 done step 1 (xtask run row, staging, args): `Boot { Kernel, LimineUefi }` in `RunFacts`; `load_address` is now `u64`; `stage_volume`, `require_limine`, `find_firmware` (shared with doctor's `-L help` search); `cargo xtask test` 546 passed, `ci --quick` exit 0.
- 2026-12-15 decision (builder) `limine.conf` text is `timeout: 0`, blank line, `/kernel`, then `protocol: limine` and `path: boot():/kernel` indented 4 spaces; spec 4.3 gives no byte-exact text, so the test pins this one (amend if the run rejects it).
- 2026-12-15 decision (builder) marker width follows the address (18 characters with `0x` above `u32::MAX`, else 10); `run_facts` keeps its `Option` under `#[expect(clippy::unnecessary_wraps)]` since all three rows exist now.
- 2026-12-15 surprise `crates/kernel-image/link/x86_64.ld` placeholder (`. = 0xffffffff80200000;` only) created so the load-address test passes; step 3 replaces it.
- 2026-12-15 lesson? `wait_for_marker` (qemu.rs) was not changed: whether it matches at a line end (xtask-14) is unverified here and matters for firmware output; check in step 4.
- 2026-12-15 done step 2 (`fetch-limine`, builder): `xtask/src/limine.rs` (`fetch(dir, url, sha, download)` with `refs::place`, `curl_args`, now `pub(crate) digest_of`); member path found by `tar -tzf`, exactly one file named `BOOTX64.EFI`, extracted alone with `tar -xzf -C extract -- <member>` into a fresh dir, refused if not a regular file; no download run. 15 new tests; `cargo xtask test` and `ci --quick` exit 0.
- 2026-12-15 decision (builder) `limine.rs` has its own 10-line `escape` (same as `image::escape_control`) because image.rs was outside the step's files; merge later if wanted.
- 2026-12-15 lesson? a "no other code path calls X" grep test must cut the source at `#[cfg(test)]\nmod tests`, not the first `#[cfg(test)]` (main.rs has an earlier one on `repo_root`).
