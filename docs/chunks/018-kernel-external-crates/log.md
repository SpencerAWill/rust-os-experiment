# 018 log: Whether kernel crates may depend on external crates

- **Status:** Living (2026-12-14)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-14 done claimed chunk 018 for #109; branch chunk/109-kernel-external-crates pushed
- 2026-12-14 decision candidate survey is narrow: `limine`, `bitflags`, `spin`, plus what M2 chunks #111 to #115 (boot, serial, panic handler, boot tests) need; M3 candidates are checked against the rule when they arise (maintainer)
- 2026-12-14 decision rule shape: default no external crate in core or guest crates; a standing allowlist where each admitted crate is one table row in ADR 0011 (evidence) plus a `deny.toml` line, added by the chunk that needs it, no ADR amendment; enforced by `cargo deny` bans (maintainer, my recommendation)
- 2026-12-14 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, deny.toml, Cargo.toml, docs/lessons/** -> docs-1, docs-3, docs-4, docs-5, docs-6, docs-7, docs-8, specs-1, specs-4, specs-6, specs-7, specs-8, interfaces-6, spikes-5, xtask-7
- 2026-12-14 decision grill cold read, main session's calls (for the maintainer to check): (1) if `cargo deny` cannot scope the allowlist, the note picks a fallback that keeps ADR 0010's layout and stops if only moving `xtask` out works; (2) candidates read from #111 to #115: #112 and #114 name the UART and Limine crate as this chunk's question; panic handler, boot tests and xtask need none; (3) architecture-specific crates are checked on the architectures they are used on; (4) dev-dependencies are outside the allowlist; (5) third-party microkernel guests are M4's; (6) #111 adds the `deny.toml` bans and is not blocked by #109, so R9 records the link
- 2026-12-14 decision the admitted-crates table lives in a living `docs/dependencies.md`, not in ADR 0011 (accepted ADRs are not rewritten); `deny.toml` is the enforced list and links each entry to its row; part C tests whether entries can carry the link (maintainer, my recommendation)
- 2026-12-14 decision spec approved by the maintainer; status Accepted
- 2026-12-14 decision step 1 (researcher, Part A): repository commit `a77b8d8585874cea6d02e1eabd75c2e330dc7054`; tools `git version 2.50.1`, no `cargo` command run in any clone. Five projects re-read at the commits chunk 017's Part A pinned (`git init`, `git fetch --depth 1 origin <commit>`, `git checkout FETCH_HEAD` into the session scratchpad), output `asterinas c4b7ed575b7b32773475b194d2ad41fb6d03765b 2026-10-12`, `tock 0fcb31d7ee368cceace6cc12eca2d1ed0903d805 2026-10-07`, `theseus 1fbfe567075a65ed749b6680db1aeb538819c70c 2024-09-22`, `redox 85743b656f69ced98f0236d08f284ef12f2620ab 2026-12-01` (gitlab.redox-os.org/redox-os/kernel), `hubris 7e436988c1fab7dd627e7e842c3f0b8b8ea07665 2026-12-11`. Hermit is new: `git ls-remote --tags` on github.com/hermit-os/kernel, `sort -V` gives latest tag `v0.13.2`; fetched it: `hermit f51061476ecaa2066779c473a683d8b35b315d9b 2026-03-13`.
- 2026-12-14 done RESULT Part A policy files: `ls -a` at each root and `find -maxdepth 3 -iname '*depend*' -o -iname deny.toml -o -name supply-chain`; output: only `tock/doc/ExternalDependencies.md` and `hermit/deny.toml` (+ `hermit/.github/dependabot.yml`); every project has a `Cargo.lock`. `grep -rIl -i "third-party crate\|external crate\|external dependenc\|new dependenc\|dependency policy\|crates\.io dependenc"` over `*.md *.mkdn *.adoc *.toml`: hits in `asterinas/Cargo.toml`, `asterinas/book/.../observability.md`, Tock (`AGENTS.md`, `doc/ExternalDependencies.md`, `capsules/README.md`, a board README, core-team notes); none in Theseus, Redox, Hubris or Hermit. A second grep for "crates.io|third-party|external crate|dependenc" in `theseus/book/src` found `book/src/design/source_code_organization.md` lines 43 to 44.
- 2026-12-14 done RESULT Part A lockfiles: `grep -c 'source = "registry'` and `grep -c 'source = "git'` per `Cargo.lock` (whole lockfile, host tools included): asterinas 173/2, hermit 280/2, hubris 462/24, redox 70/1, theseus 164/16, tock 36/4.
- 2026-12-14 done RESULT Part A Tock: `cat -n doc/ExternalDependencies.md` (381 lines): general policy lines 31 to 37; rationale lines 48 to 61 ("As of May 2023, cargo does not provide a robust way to audit and prohibit `unsafe` within a dependency hierarchy"); selection criteria lines 95 to 136; core kernel lines 192 to 209 ("must be vendored", lone exception for crates "maintained by the Tock project itself"); `tock-registers` and `flux-rs` exceptions lines 213 to 298; README "External Dependencies" section with `cargo tree` lines 318 to 324; PR template lines 334 to 341. `kernel/Cargo.toml` lines 18 to 22: `tock-registers` (workspace), two path crates, `flux-rs` by `git` and `rev`, optional; root `Cargo.toml` line 145 `tock-registers = { version = "0.10.0", default-features = false }`. Registry packages in `Cargo.lock` (awk over `[[package]]`): 36, the RustCrypto set (`p256`, `ghash`, `sha2` and their trees), `syn`/`quote`/`proc-macro2`/`unicode-ident`, `libc`, `tock-registers`. Declared by `capsules/ecdsa_sw/Cargo.toml` line 14 (`p256`), `capsules/aes_gcm/Cargo.toml` line 15 (`ghash = "0.4.4"`), `boards/raspberry_pi_pico_w/Cargo.toml` line 24 (`tock-firmware-cyw43`, `git` without `rev`), test board configurations and `tools/`. CI: `grep -i "cargo tree\|cargo-deny\|external dep"` over `tools/`, `.github/`, `Makefile` finds no dependency check (only a `Makefile` line 121 error message about host tools).
- 2026-12-14 surprise Tock `capsules/ecdsa_sw/README.md` "Dependency Tree" lists `tock-registers v0.9.0` and `zeroize v1.8.1` with a contributor's absolute paths, while `Cargo.lock` has `tock-registers` 0.10.0 and `zeroize` 1.8.2: the documented tree has drifted from the lockfile.
- 2026-12-14 done RESULT Part A Tock core-team notes: `grep -n -i "external dep" doc/wg/core/notes/core-notes-2023-0*.md core-notes-2025-*.md core-notes-2026-*.md`; read `core-notes-2023-05-19.md` lines 19 to 45 (Amit: "In the past, however, Hudson spent a huge amount of time reimplementing 6LowPAN and UDP and such in a way that was Tock-specific because we don't have a way of reasoning about whether a third-party dependency is using unsafe, or if a version bump starts to"; Hudson: "Because of this limit on auditability / enforcement, we have been very resistant to any external crates") and `core-notes-2025-03-26.md` lines 43 to 48 (a capsule's `0.13.0` requirement admits semver-compatible versions; Hudson suggests requiring a git hash "as part of avoiding compromises in the software chain").
- 2026-12-14 done RESULT Part A Hubris: no policy file; `grep -n -i "depend\|crate" CONTRIBUTING.md FAQ.mkdn` and a grep of `doc/*.adoc` for "external|third.party|crates.io|dependenc" find no dependency rule. `sys/kern/Cargo.toml` lines 6 to 42: normal deps `bitflags`, `byteorder`, `serde`, `ssmarshal`, `zerocopy`, `zerocopy-derive` (all `workspace = true`) plus path crates; `cortex-m` under `cfg(target_os = "none")`; build deps `anyhow`, `indexmap`, `proc-macro2`, `quote`, `ron`, `serde`, `syn`. Root `Cargo.toml`: `[workspace.dependencies]` from line 33 with version requirements (line 40 `bitflags = { version = "2.5.0", default-features = false }`); "# Oxide forks and repos" line 145, 21 `git =` lines, every one with `rev =` (`grep "git =" | grep -v "rev ="` prints nothing); `[patch.crates-io]` line 168 to 170 replaces `ssmarshal` with a fork at a `rev`, comment pointing to an upstream merge request. FAQ.mkdn lines 238 to 258: the Rust Embedded HAL "is generally unsound in unprivileged mode", PACs "_generally_ safe" with exceptions, unsoundness reported upstream in July 2020 "and it has not been fixed". CI: `grep -rn "locked\|frozen" .github/workflows` finds only `build/check-tools.sh --locked` (ci.yml line 104); no cargo-deny, cargo-vet or cargo-audit found in `.github` or `build`.
- 2026-12-14 done RESULT Part A Asterinas: root `Cargo.toml` line 222 "# External dependencies only for unsafe crates (i.e., crates under ostd directory)", line 223 `acpi = "=5.2.0" # This upstream often bump minor versions with API changes`, line 226 `minicov = "=0.3.8"` with an LLVM-mismatch comment, line 232 `uart_16550 = "0.3.0"`, line 238 "# External dependencies only for safe crates (i.e., crates under kernel or osdk/deps directories)", line 246 `aes-gcm` with `force-soft` and a comment that the software path uses `unsafe` "rarely", line 261 `smoltcp` from an Asterinas fork by `git` and `tag`, line 274 "# External dependencies for both safe and unsafe crates", line 280 `inherit-methods-macro` by `git` and `rev`, line 288 `spin = "0.9.4"`. `ostd/Cargo.toml` `[dependencies]` includes `bitflags`, `spin`, `smallvec`, `zerocopy`, `log`, and target tables for x86_64 (`acpi`, `multiboot2`, `x86`, `x86_64`, ...), riscv64 (`fdt`, `riscv`, `sbi-rt`), aarch64 (`fdt`, `unwinding`). `uart_16550` is used only by `ostd/libs/linux-bzimage/setup/Cargo.toml`. Book: `coding-guidelines/for-maintainability/rust-specific/crates-and-modules.md` rule `workspace-deps` (lines 3 to 8); `for-maintainability/process.md` line 19 commit verb `Bump`; `for-development/observability.md` line 12 "Do not use the third-party [`log`] crate directly". CI: `.github/workflows/check_licenses.yml` runs `apache/skywalking-eyes` with `.licenserc.yaml` (header checks: "check that each source file contains the license header lines"); no cargo-deny, cargo-vet or cargo-audit found.
- 2026-12-14 done RESULT Part A Theseus: `book/src/design/source_code_organization.md` line 44: "Theseus does depend on many external, third-party crates ... This is currently allowed for all crates ... In the future, we may restrict or forbid ..."; `libs/README.md` lines 3 to 8 (third-party libraries in-tree or as submodules, "must not depend" on kernel crates); `ports/README.md` (ported third-party libraries, mostly submodules). Root `Cargo.toml` `[patch.crates-io]` lines 103 to 123: forks of `volatile`, `getopts`, `libc` (`branch = "theseus"`), `bincode` ("the version on crates.io doesn't handle no_std features correctly"), and wasmtime-related crates, by `git` with a `branch` or no ref, none with `rev`. `grep -h -E '^(spin|log|x86_64|zerocopy|...) *=' kernel/*/Cargo.toml | sort | uniq -c`: `spin = "0.9.4"` 66, `log = "0.4.8"` 58, `x86_64 = "0.14.8"` 20, `zerocopy = "0.5.0"` 18, `volatile = "0.2.7"` 12, `irq_safety` by `git` 8, `bitflags = "2.4.1"` 7.
- 2026-12-14 done RESULT Part A Redox kernel: no policy file; `grep -n -i "dependenc\|crates.io" README.md ARM-AARCH64-PORT-OUTLINE.md` prints nothing. `Cargo.toml` lines 10 to 39: build deps `cc`, `toml`; deps `arrayvec`, `bitfield`, `bitflags = "2"`, `fdt` by `git` and `rev` (line 18), `hashbrown`, `linked_list_allocator`, `slab`, `smallvec`, `spin = { version = "0.9.8", features = ["lazy"] }` (line 30), `object`, `rustc-demangle`, plus path crates `redox_syscall`, `rmm`; lines 76 to 81 target tables: `raw-cpuid`, `x86` on x86/x86_64, `sbi-rt` on riscv. No CI dependency check found (`grep -i "cargo.deny\|cargo deny\|cargo-vet\|cargo audit" .gitlab-ci.yml` prints nothing).
- 2026-12-14 done RESULT Part A Hermit (`v0.13.2`): `deny.toml` lines 1 to 23: `[graph] targets` = `x86_64-unknown-none`, `aarch64-unknown-none-softfloat`, `riscv64gc-unknown-none-elf`, `all-features = true`; `[advisories] ignore` RUSTSEC-2024-0436 (`paste` unmaintained, "but finished"); `[licenses] allow` six licences, `confidence-threshold = 1.0`; no `[bans]` or `[sources]` table. `.github/workflows/ci.yml` lines 17 to 30: cargo-deny job with matrix `advisories` and `bans licenses sources`, `continue-on-error` for advisories with comment "Prevent sudden announcement of a new advisory from failing ci"; lines 85 to 86 `cargo update -w --locked`. `.github/dependabot.yml`: weekly updates for `cargo` (root and `hermit-builtins`), `rust-toolchain`, `github-actions`. `Cargo.toml`: `[dependencies]` lines 300 to 342 list 41 names (one, `hermit-macro`, a path crate), `smoltcp` in its own table line 343, target tables lines 362 to 389 (x86_64: `free-list`, `raw-cpuid`, `uart_16550 = "0.4"`, `x86_64`, `memory_addresses`; aarch64: `aarch64-cpu`, `arm-gic`, `arm-pl011-uart = "0.4"`, `semihosting`, `memory_addresses`; riscv64: `riscv`, `sbi-rt`, `semihosting`, `tock-registers`, `trapframe`, `memory_addresses`), `[patch.crates-io]` line 409 to 410 `safe-mmio` from a Hermit fork by `branch`.
- 2026-12-14 done Part A web searches (WebSearch, standard): "Redox OS kernel policy external crates dependencies crates.io book": no Redox kernel or book page on a crate policy among the results (results: lib.rs/docs.rs pages for `libredox`, the Redox book porting chapter, a Tock mirror, Rust for Linux third-party crates, Fuchsia supply-chain pages). "Hubris Oxide kernel third-party crates dependencies policy": no Hubris policy among the results (results: Fuchsia external-crate review pages, Rust for Linux, rust forge, unrelated crates).
- 2026-12-14 done Part A WebFetch doc.rust-lang.org/cargo/commands/cargo-update.html (as served 2026-12-14): `--locked` "Asserts that the exact same dependencies and versions are used as when the existing `Cargo.lock` file was originally generated. Cargo will exit with an error when either of the following scenarios arises": "The lock file is missing", "Cargo attempted to change the lock file due to a different dependency resolution".
- 2026-12-14 surprise of six projects only Tock has a written admission rule for kernel crates, and only Hermit runs `cargo deny` (licences, advisories, sources; no `[bans]`); none has a crate allowlist enforced in CI.
- 2026-12-14 done RESULT Part A quotes: a `python3 -I` script joined whitespace (and stripped `*` and `\`) in each cited file of the clones and checked 38 quoted passages of `a-practice.md` by substring; all 38 printed `OK`, none `MISS`.
- 2026-12-14 done step 1: wrote `docs/research/external-crates/README.md` and `a-practice.md`; listed the folder in `docs/research/README.md`.
- 2026-12-14 lesson? a written dependency tree in a README (Tock's rule) drifts from `Cargo.lock` unless a check regenerates it; if `docs/dependencies.md` records a tree or a version, CI should compare it with `Cargo.lock` or `cargo tree`.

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
