---
name: grill
description: Grill a draft spec (or plan, ADR or design doc) with the maintainer until no decision is left open - a cold read first, then questions one at a time (small batches only when independent) with recommended answers, each answer written into the document as it is given. Use after drafting a spec and before asking for its approval, or when asked to "grill me" on a design.
argument-hint: "<path to the spec or design document>"
---

# Grill

Turn a draft into one the maintainer can approve without surprises. Method from Matt Pocock's [`grilling` skill](https://github.com/mattpocock/skills/tree/main/skills/productivity/grilling) (MIT), written for this repository; the workflow is in [docs/workflow.md](../../../docs/workflow.md#the-grill).

Document: `$ARGUMENTS` (default: the `spec.md` of the chunk on the current branch, the one whose `spec.md` the branch added: `git diff --find-renames --name-only --diff-filter=A origin/main...HEAD -- 'docs/chunks/*/spec.md'`). Its chunk's `log.md` is the record. If the document is already `Accepted`, what you change is an amendment: the maintainer approves it like the original, and the status line notes the amendment and its date.

**Grilling probes the design, never the maintainer.** Every question is an open decision or a challenge to an assumption, tied to what it would change. Never ask a question whose answer you are testing for.

## 1. Cold read

Dispatch `spec-reader` (`.claude/agents/spec-reader.md`) with only the document's path and the lesson IDs from the `lessons:` lines in its chunk's log (`cargo xtask log show --tag done` prints them; none if there are none). It returns the questions a builder would have to guess at, ranked.

While it reads, if the document declares Rust API (signatures, trait shapes or usage examples), check that API yourself:

- **Compile it.** Write a stub crate in the scratchpad with the declared signatures, `todo!()` bodies and every example, and build it with `cargo +<channel> build --offline`, `<channel>` read from the repository's `rust-toolchain.toml` (the scratchpad is outside the repository, so the file does not apply there), and for the target the document names if it is not the host's. The stub uses only `core`, `std` and crates already in `Cargo.lock`, each pinned to its locked version (`name = "=<version>"`, so no other version can be added), and gets a copy of the repository's `Cargo.lock` before it is built (so transitive dependencies keep their locked versions, since `--offline` otherwise resolves them to any version in the shared registry cache). Before building, resolve without running any build script (`cargo +<channel> tree --offline --target all --prefix none --format '{p}'`; without `--target all` it lists the host's dependencies only, and misses a crate pulled in for the document's target) and check that every package and version it lists, other than the stub, is in the repository's `Cargo.lock`: cargo's own message for an added crate varies (`Adding`, `Locking`, `Downgrading`), so do not rely on it. Any package not in the lock is a question for step 2, not something to build; an example that needs another crate is a question for step 2, not a new dependency, since its build scripts would run on the host outside `deny.toml`. Each error is a question for step 2, never something to leave to the builder. A cold read takes signatures on trust: the engine's M3.3 reached a spec awaiting approval with a query signature that did not compile.
- **Check it against the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html):** naming (`x`/`x_mut`, `iter`, conversions), common traits (`Debug`, `Default`), error types that implement `Error`, sealed traits, `#[must_use]`, invariants a type could enforce instead of a panic. Each break goes to step 2.

## 2. Sort

For each question, and anything you noticed yourself:

- **Answered already** by the repository or the conversation: write the answer into the document.
- **Minor**, a choice that changes a detail but no requirement, goal or verification the document states (the cold reader tags these `detail`): settle it, write it in marked as yours ("*(main session's call)*"), and keep a list of these calls. One `decision` log line lists them.
- **A fact** you can look up (in the code, the docs, or the web): look it up, or send a read-only agent, before the first question, and write the result into the document as a recorded fact (the command and what it printed). Facts are never asked; a question that depends on one is sorted after its lookup.
- **The maintainer's:** only they can answer it, and the answer changes what gets built. These are the questions of step 3.

## 3. Questions

**One question at a time by default.** A follow-up built on the maintainer's real answer goes further than one built on your guess of it.

Each question: the decision in plain words, why it matters (what it changes), your recommended answer and its trade-off; when there are named options, sketch each briefly. Word it so that "yes" accepts your recommendation.

**Batch only independent questions**, at most three: no possible answer to one may change whether another is asked, what its options are, or what you would recommend for it. Check every pair before batching and say in one line why they are independent. When unsure, ask one at a time. Number the questions in a batch.

Before the first question, check that the chunk's `log.md` has a `## Metrics` heading (`cargo xtask log` fails without it, as in step 4); if not, stop and ask the maintainer, recommending that they add the heading, and do not edit the log by hand. Then commit the document and `log.md` with step 2's edits, so nothing is lost while you wait. After each answer, recompute what is open: an answer can settle other questions or open new ones (a split, a new dependency). Ask the next question that the remaining ones depend on.

## 4. Record as it goes

Before the next question, write every answer into the document (as decided, in the section the decision belongs to, not as a transcript; the Open questions section holds only what is still open, so move an item out when it is decided) and add one `decision` line per answer, or one line per batch, with `cargo xtask log decision '<text>'` (single-quoted, each `'` in the text written as `'\''`, as step 5.3 does). If the chunk's `log.md` has no `## Metrics` heading (a chunk older than the template), the command fails: stop and ask the maintainer as step 3 says, instead of editing the log by hand. Commit the document and log. A killed session must lose nothing.

## 5. End

When nothing is open:

1. List the calls you made yourself (step 2's minor list and anything else you decided), so the maintainer can check them while reading.
2. For a chunk spec, re-check the light-tier conditions on its final paths as [stage 2](../chunk/stages/2-grill.md) says ([workflow](../../../docs/workflow.md#light-chunks)), so a standalone `/grill` does it too. A spec with no `Tier` field (an older one) is treated as full; do not add the field.
3. For a chunk spec that is not an amendment (not already `Accepted`; an amendment updates `summary.md` and asks none; a chunk numbered below 034 has no `summary.md`, so it gets none and no questions, as `check-docs` starts at 034), explain the change in a few paragraphs from its `summary.md` and ask 2 or 3 comprehension questions, at least one an application question; the maintainer answers in the same reply as the approval, and you log it, single-quoted as stage 7 step 4 says ([the rule](../../../docs/workflow.md#the-loop), "The summary and the comprehension check"). This adds no wait and no gate.
4. Give the document's path and ask for approval.

Approval is the spec wait of the chunk loop. On approval, return to the loop ([stage 2](../chunk/stages/2-grill.md)).
