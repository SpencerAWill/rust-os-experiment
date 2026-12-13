# 017: Crate and workspace layout

- **Status:** Implemented (PR #110, 2026-12-13)
- **Kind:** research · **Milestone:** M1 (research and architecture decisions) · **Depends on:** none (M1.1 and M1.2 are done: [ADR 0004](../../adr/0004-privilege-model.md), [ADR 0005](../../adr/0005-boot-path-and-toolchain.md); constrained by [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md), [ADR 0007](../../adr/0007-exokernel-interface.md) and [ADR 0009](../../adr/0009-interposition-placement-and-first-feature.md)) · **Decides:** ADR 0010 (crate and workspace layout)
- **Issue:** #8
- **Estimated size:** about 1100 changed lines of documents (note about 450, ADR about 120, the rename and other edits to existing documents about 350) and a spike of about 200 lines of throwaway code; no product code

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

The question: how are crates and the workspace laid out for several binaries and targets? This chunk also applies the rename of "shim" to "interposition" (#107, which [ADR 0009](../../adr/0009-interposition-placement-and-first-feature.md) decision 9 puts before the crates are named), so that no crate, module or feature is named "shim". The note studies how the core, the shared interface, the boot adapters, the guest library OSes, the interposition point and the spikes divide into crates, which crates host the confined `unsafe` modules, and how one workspace builds and checks them for three bare-metal targets and the host. Now, because M2's first chunk creates the crates and cannot start without it. At the end there is a research note with every claim cited, the rename applied, a scratch spike that measures Cargo's behaviour on a mixed workspace, and an accepted ADR 0010; no product code.

## 2. Goals and non-goals

**Goals**

- Decide the **units**: which crates exist, in what dependency order, and what each owns. At least: the core (per [ADR 0004](../../adr/0004-privilege-model.md) in kernel mode on all three architectures), the interface the core and guests share ([ADR 0007](../../adr/0007-exokernel-interface.md)'s call and event records; the issue's "shared ABI"), the boot-information structure and its adapters ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decision 1), the per-architecture code, the interposition point ([ADR 0009](../../adr/0009-interposition-placement-and-first-feature.md): inside the core, features compiled out), the guests (the issue's "two kernels": two microkernels or library OSes in user mode, M4), `xtask` and the spikes.
- Decide the **seam** between host-testable logic and hardware access, which [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md) left to this chunk, and **where the confined `unsafe` modules sit**, so that the lint shape of ADR 0006 decision 2 (`forbid` on a crate with none, `deny` plus `allow` on named modules elsewhere) is applied per crate.
- Decide the **workspace mechanics**: one workspace or several, `members`, `default-members` and `exclude`, how a crate gets its target without the unstable `per-package-target`, where the target list is declared, how `[workspace.lints]` and profiles apply, and what `cargo xtask test`, `clippy`, `doc` and `deny` do with a `no_main` binary member.
- State the **rules** for adding a crate (naming, what may depend on what, where `unsafe` may appear), so a later chunk does not reopen the layout.
- Apply the **rename** of #107 (maintainer, 2026-12-13: folded into this chunk, against ADR 0009 decision 9's separate chore): in the living documents and in accepted ADRs the word "shim" becomes "interposition" (§4.5).
- State what **M2's first chunk creates**: the crates and files, and the checks ADR 0006 already assigns to M2's tooling chunk.

**Non-goals**

- No crates and no product code: M2's first chunk creates them (maintainer, 2026-12-13). The spike is scratch code under `spikes/`, outside the workspace.
- **External dependencies of kernel crates** (for example `limine`, `bitflags`, `spin`): out of scope (maintainer, 2026-12-13). The layout assumes none, as ADR 0006 says until it is decided, and names where one would land. A follow-up issue is opened at close-out.
- The call ABI's values, the Rust spelling of its names, and the interface itself: [ADR 0007](../../adr/0007-exokernel-interface.md)'s and M3's. This chunk decides the crate that holds the shared records, and its name (ADR 0007 left "the ABI crate's name" to #8), not their contents.
- Build and run tooling (`cargo xtask build/run`, image building, QEMU passing drives): M2's tooling chunk. This chunk says what that tooling must be able to do with the layout.
- The x86_64 fallback loader ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decision 4): the ADR gives it a place in the layout and a target slot; no more, since it is used only if Limine does not boot.
- The guests' internals. Only how their crates are built, what they depend on and which target they use.
- No change of decision in ADRs 0003 to 0009: the only edits to them are the rename's term changes and one-line annotations (R8, R12). If the note finds an ADR wrong, it stops and asks.

## 4. Reference-level design

### 4.1 Inherited constraints

From the accepted ADRs, each to be re-checked against its text before the note relies on it (specs-6):

- **ADR 0004:** the core runs in kernel mode, guests in user mode, on all three architectures.
- **ADR 0005:** the core is linked in the higher half; the targets are `x86_64-unknown-none`, `aarch64-unknown-none-softfloat` and `riscv64imac-unknown-none-elf`, plus `x86_64-unknown-uefi` if its fallback is used, on stable Rust with the prebuilt `core`; one boot-information structure owned by the core and filled by a small adapter per boot path; under the fallback the loader and the core are two binaries. Today `rust-toolchain.toml` lists `x86_64-unknown-none`, `aarch64-unknown-none` and `riscv64gc-unknown-none-elf` (the spikes' targets), which differ; the note says where the target list will live.
- **ADR 0006:** `unsafe` only in named modules; no mandatory safe-wrapper crate; host tests are unit tests of `no_std` library crates under the `std` harness, and a `no_main` binary with a `#[panic_handler]` is kept out of host test runs (E0152); spikes are outside the workspace and exempt.
- **ADR 0007 and 0009:** the shared interface is a crate both sides use; the interposition point is inside the core, and its features compile to nothing when off.
- **Today's workspace:** one member (`xtask`), `spikes` excluded, resolver 3, edition 2024, `[workspace.lints]`, Rust 1.100.0.

### 4.2 The note: `docs/research/crate-layout/` (README index, one file per part)

| Part | Question | Evidence that would settle it |
|---|---|---|
| A. Practice | How do comparable Rust kernels divide into crates, and what does each division cost or buy (host tests, `unsafe` confinement, several targets, several binaries)? Asterinas, Tock, Theseus, Redox, Hubris, and the `bootloader` crate's own split | each project's public repository at a named tag: workspace manifests, directory tree, crate-level lint attributes; the Asterinas paper already cited by [testing-and-unsafe §1.2](../../research/testing-and-unsafe/1-unsafe-practice.md). Structure only; no code is copied ([ADR 0001](../../adr/0001-licence-and-originality.md)) |
| B. Units | What crates does this project need, given ADRs 0004 to 0009? For each: its target (host, bare-metal, user-mode guest), what it owns, whether it may contain `unsafe` | Part A; the ADRs' decisions listed in §4.1; [exokernel-interface](../../research/exokernel-interface/README.md) for what the shared crate holds; [interposition G](../../research/interposition/g-m5-inherits.md) for what compiles out |
| C. The seam | Where does host-testable logic end and hardware access begin, per architecture: traits, a per-architecture crate, or `cfg` inside one crate? What does each allow a host test to reach? | ADR 0006 decision 6; [testing-and-unsafe §2](../../research/testing-and-unsafe/2-host-tests-and-tools.md); the spike (Part E) |
| D. Confinement | Which crates are `forbid`, which `deny` with named `allow` modules, and how does the layout keep a later `allow` visible? How does a crate inheriting `[workspace.lints]` set `unsafe_code` (the manifest cannot, a source attribute can)? | [testing-and-unsafe §1.4](../../research/testing-and-unsafe/1-unsafe-practice.md); the spike, with a negative case per denied lint (spikes-5) |
| E. Workspace mechanics | One workspace or several; `default-members`; selecting a target per crate without `per-package-target`; profiles (`panic = "abort"` applies only at the workspace root); resolver 3 and feature unification across targets, which matters for interposition features; what `cargo xtask test`, `clippy`, `doc` and `deny` do with a bare-metal member; `rust-analyzer` with several targets | the Cargo reference at the version shipped with Rust 1.100.0; the existing note [boot-path §4](../../research/boot-path/4-targets-and-channel.md) on `per-package-target`; **a scratch spike** (below) |
| F. Guests | How are two guest library OSes and their shared pieces built: which target triple, whether one crate per guest, what they share with the core only through the interface crate, how a guest binary is embedded or loaded by the core's images | ADR 0004 and 0007 on domains; the targets table of [boot-path §4](../../research/boot-path/4-targets-and-channel.md); Part A |
| G. Fit and what M2 creates | The chosen layout against ADR 0003's goals and S1 to S4; the list of crates, manifests and checks M2's first chunk creates; the rules for adding a crate; the follow-up work | Parts A to F, judged by §4.4 |

### 4.3 The spike: `spikes/crate-layout/`

A scratch workspace, outside the repository workspace, with the same shape as the candidate layouts: a few `no_std` library crates (logic, an interface crate, a crate with a confined `unsafe` module), a `no_main` bare-metal binary for each of the three ADR 0005 targets, and a host-built crate that depends on the libraries. It follows the layout of [spikes/README.md](../../../spikes/README.md) and is **kept** after the chunk, as the other spikes are, so its measurements can be re-run. `cargo xtask spike check`, which `ci` runs on every directory under `spikes/`, accepts only a `[package]` with at least one `[[package.metadata.spike.run]]` for `aarch64` or `riscv64`, and builds the triples fixed in [`xtask/src/spike/metadata.rs`](../../../xtask/src/spike/metadata.rs) (`aarch64-unknown-none`, `riscv64gc-unknown-none-elf`). So the spike's root is a package whose `no_main` binary builds for those two triples and declares one run (the run is declared to pass the check; the note claims no boot), and the root carries a `[workspace]` of the member crates. `xtask` is not changed. The ADR 0005 triples (`x86_64-unknown-none`, `aarch64-unknown-none-softfloat`, `riscv64imac-unknown-none-elf`, and `x86_64-unknown-uefi` for the fallback loader's slot if its prebuilt library installs here) are built by commands recorded in `log.md`, not by `spike check` *(main session's call)*. A scratch workspace of this shape measures, each with the command and output in `log.md` (docs-3, specs-4):

1. `cargo test --workspace`, nextest and clippy with a bare-metal `no_main` member present: what fails and what flag or `default-members` setting avoids it (the E0152 pitfall of ADR 0006, re-measured on a workspace).
2. Building one binary per target from one workspace, with `--target` on the command line and with `[build] target` in a crate-local `.cargo/config.toml`, and how each interacts with `--workspace`.
3. Lint inheritance with the ADR 0006 shape: `forbid` in a safe crate, `deny` plus a named `allow` in a crate with `unsafe`, a negative case per denied lint on a scratch copy, and each one's scope (spikes-5).
4. Feature unification: whether an interposition-style Cargo feature turned on for one binary leaks into another binary or into the host build of the same library under resolver 3.
5. Whether a spike library's tests run and lint as spikes-7 says.

It is exempt from ADR 0006 rules 1 to 4 and follows them as a trial ([ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md), decision 5). Booting is not required: the question is the build and check structure, not the boot. If a measurement needs a boot to be meaningful, the note says so and marks it unverified.

### 4.4 Decision criteria

The ADR chooses by these, in order *(main session's call)*: (1) fits ADR 0003's goals and S1 to S4, losing none; (2) every ADR 0006 check (host tests, the lint shape, Miri on the confined modules) runs on the layout with the existing `cargo xtask` commands or a named, small change to them; (3) `unsafe` is confined by crate boundary or by a named module, and a new `allow(unsafe_code)` shows in review; (4) a change that adds a guest, an architecture or an interposition feature adds a crate or a module and changes no existing one; (5) fewest crates that meet (1) to (4), since each crate adds a manifest to keep consistent.

### 4.5 The rename (#107)

Scope, from [interposition F.5](../../research/interposition/f-name.md#f5-proposed-for-adr-0009) *(main session's calls where marked)*:

- **Renamed:** "shim" becomes "interposition", "interposition point", "interposition features" or "interposition settings" as the sentence needs, in the living documents (`README.md`, `docs/research/` notes other than the records below, `docs/roadmap.md`, `docs/adr/README.md`) and in accepted ADRs 0003, 0004, 0006, 0007 and 0009. In an accepted ADR only the term changes, never a decision. ADR 0009 gets a one-line annotation stating that the rename was applied in this chunk *(call)*.
- **Files:** `docs/research/shim-layer.md` and ADR 0009's file name change, with every link to them updated; the new names are chosen in the plan *(call)*. ADR numbers stay.
- **Kept as written:** `docs/chunks/` (specs, plans, logs of other chunks), `docs/research/sources/gemini-architecture-conversation.txt`, and the places that quote or discuss the old word on purpose (`docs/research/interposition/f-name.md`, which proposed the rename).
- **Outside the repository:** `infra/github/index.ts` holds the M5 milestone's description; the file is edited, but the milestone changes only when the maintainer runs `pulumi up`, so the pull request says so and the close-out reminds. #107 is closed by this chunk's pull request.
- **Compatibility adapters** keep ADR 0007's names, compatibility domain and personality domain; "shim" is not given to them (F.5).

## 5. Requirements

- **017-R1** The note MUST cover Parts A to G of §4.2, each with its evidence cited by document, version and section or by repository, tag and path.
- **017-R2** Every "measured here" claim MUST cite the `log.md` entry that holds the command, its output and the commit it ran on (docs-3, specs-4).
- **017-R3** The spike MUST measure the five items of §4.3, each with a positive and, where the item is a rule, a negative case.
- **017-R4** The note MUST state, for each crate in the chosen layout, its name, target, dependencies, whether it contains `unsafe` and its lint shape.
- **017-R5** The note MUST state the seam of Part C per architecture and what a host test can reach through it.
- **017-R6** The note MUST say how each ADR 0006 check (host tests, the lint shape, Miri on the confined modules, QEMU boot tests) runs on the layout, and which need a change to `xtask`.
- **017-R7** The note MUST list the mechanisms and manual sections any claim about a target or architecture relies on, per architecture, or say that none is relied on ([docs-7](../../lessons/docs.md)).
- **017-R8** ADR 0010 MUST state the decision, its consequences, the alternatives rejected, the cost of changing later, and the items left open with a named place. It MUST NOT change a decision of ADRs 0003 to 0009; their only edits are R11's annotations and R12's term changes.
- **017-R9** ADR 0010 MUST name the shared interface crate and say what M2's first chunk creates.
- **017-R10** The note and ADR MUST NOT take up whether kernel crates may use external crates; they state the layout's assumption (none) and where one would land.
- **017-R11** `docs/research/open-questions.md` row 6 and the roadmap MUST be updated to point to ADR 0010, and each accepted ADR that defers something to #8 (ADRs 0005, 0006, 0007 and 0009; `git grep -n '#8'` over `docs/adr/` lists them) MUST get a one-line annotation pointing to ADR 0010.
- **017-R12** After the rename, `git grep -i -w 'shim'` MUST print lines only in the paths §4.5 keeps (`docs/chunks/`, the transcript, `docs/research/interposition/f-name.md`) and in lines that name the old word on purpose (each such line's file listed in `log.md`), and no link MUST be broken (`cargo xtask check-docs`). No crate, module, file, feature or heading in new documents is named "shim".

## 6. Cross-cutting concerns

- **`unsafe`:** none in this chunk's product; the spike is exempt (ADR 0006 decision 5) and follows the policy as a trial. The ADR decides which crates may contain `unsafe`.
- **Privilege and trust boundaries:** the layout decides which crates the core trusts (its own) and which guest crates link only against the shared interface; a guest crate MUST NOT depend on the core's internals. The note states the dependency direction.
- **Architecture portability:** x86_64, aarch64 and riscv64; the note says what is shared and what is per architecture. Each architecture's code is per ADR 0005's target; no claim about an instruction or register is needed (a layout decision), and R7 says so if that holds.
- **Concurrency and memory ordering:** n/a, because the layout holds no code; where a concurrent structure would sit is named only as far as Part C's seam needs.
- **Interfaces and ABI:** names the crate that holds the shared records and which crates may depend on it; the records' layout is ADR 0007's and stays unfrozen.
- **Goals and scenarios (ADR 0003):** the criteria of §4.4 apply; the ADR says what each of S1 to S4 and role 2 gains or loses (for example, whether separate guest crates keep S2's two kernels independent, and whether per-crate `unsafe` confinement helps role 2's audit).
- **Hardware and specification assumptions:** none beyond ADR 0005's targets; the sources are the Cargo reference and rustc book at Rust 1.100.0 and the public repositories of Part A. Each is fetched from the publisher, never from a URL in the issue; none is a PDF, and none is in `reference/text/`.
- **Testing level:** the spike's measurements are host builds, tests and lints, and `--target` builds without booting; the layout's QEMU boots are M2's.
- **Performance:** n/a, because the layout adds no code path; build time of the workspace is noted if the spike measures it.
- **Documentation:** the note and the ADR, the ADR index, open-questions row 6, the roadmap, `spikes/README.md` for the new spike, and the renamed documents of §4.5.
- **Policy changes:** none to CI-enforced policy. Editing accepted ADRs for a term (§4.5) is not a change of decision; the maintainer approved folding the rename in (2026-12-13). The ADR names changes it requires of M2's tooling chunk (ADR 0006 assigned the `allow(unsafe_code)` list check to it); it makes none.

## 7. Alternatives considered

- **Run #107 first, or waive its order** (the maintainer chose to fold it in, 2026-12-13): running it first would pause this chunk; waiving would leave "shim" in the documents this chunk cites.
- **Also create the empty crates** (rejected by the maintainer, 2026-12-13): it would mix a research chunk with build work and touch `xtask` and CI policy.
- **Docs only, no spike** (rejected by the maintainer, 2026-12-13): the workspace-wide behaviour of `no_main` members is measured, not read.
- **Decide the dependency policy here** (rejected by the maintainer, 2026-12-13): a separate question with licence, vendoring and originality parts.
- **Candidate layouts the note must weigh** *(main session's call, not a preference)*: one crate with modules per part; a handful of crates split by target and trust (interface, core logic, per-architecture, boot adapters, interposition, guests); a crate per concept as in Theseus; Asterinas-style confinement of all `unsafe` in one low-level crate (ADR 0006 chose against a mandatory safe-wrapper crate; the note says what it costs to leave that choice).

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | review-sources checks each cited claim against its source; `cargo xtask check-docs` for links and the README |
| R2 | a grep of the note for "measured here", each with a log entry that exists (docs-3); review-sources |
| R3 | the spike's README lists the five items; `log.md` holds each command and output; `cargo xtask spike check` builds it and runs `cargo deny` |
| R4, R5, R6, R9 | review-spec reads the note's per-crate table, per-architecture seam and per-check table; the ADR's decision names each crate and the M2 list |
| R7 | review-sources checks the per-architecture list against the manuals or the statement that none is relied on |
| R8, R10 | review-spec compares ADR 0010 to the sections the requirement names, and `git diff main...HEAD -- docs/adr/` shows only ADR 0010, the index, annotations and term changes (review-spec reads each changed line of the accepted ADRs for a changed decision); a grep of the note and ADR for "external crate" shows only the out-of-scope statement |
| R11 | `git diff main...HEAD` shows the named edits in `docs/adr/0005*`, `0006*`, `0007*`, `0009*`, open-questions and the roadmap; `cargo xtask check-docs` |
| R12 | `git grep -i -w 'shim'` run at the final commit, output in `log.md` with its commit (specs-1, specs-4); `cargo xtask check-docs`; `pulumi` reminder in the pull request |

## 9. Done when

- [x] The note covers Parts A to G, with every claim cited. (review-sources, 2 rounds, claims checked)
- [x] The spike's five measurements are in `log.md`, each with its command, output and commit. (log `RESULT` entries)
- [x] ADR 0010 is Accepted with the maintainer's approval. (Maintainer approved in the close-out session, 2026-12-13, after the crate split, the rejected alternatives and the unverified parts were explained.)
- [x] Open-questions row 6, the roadmap, the ADR index and the annotations of R11 are updated. (log step 10)
- [x] The rename of §4.5 is applied, and #107 is closed by the pull request. (log step 11 and the R12 grep; the PR says `Closes #107`)
- [x] A follow-up issue for kernel crates' external dependencies is open (at close-out). (#109)
- [x] `cargo xtask ci` passes; reviews are recorded. (exit 0 on `b69f1b8`; reviews in the PR)

## 10. Open questions

None. Everything the grill raised is decided above or marked as the main session's call.

## 11. Prior art and sources

- **Cargo reference** (workspaces, profiles, features and resolver, `per-package-target`, `[lints]`) and the **rustc book** (targets), at the version shipped with Rust 1.100.0, from doc.rust-lang.org and the `rust-lang` repositories at tag 1.100.0.
- **Kernels' public repositories**, structure only: Asterinas (OSTD and the kernel crates), Tock (`kernel`, `chips`, `boards`, `capsules`), Theseus, Redox, Hubris; the `bootloader` crate. Tags and paths are named in the note.
- **This repository:** ADRs 0004 to 0009 and their notes; [testing-and-unsafe](../../research/testing-and-unsafe/README.md), [boot-path §4](../../research/boot-path/4-targets-and-channel.md), [interposition G](../../research/interposition/g-m5-inherits.md), [shim-layer](../../research/interposition-seed.md) (the seed note's `exo-shim` crate, unverified).
