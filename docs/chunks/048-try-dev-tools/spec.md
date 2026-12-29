# <NNN>: <title>

- **Status:** Template (2026-12-05). Copy into the chunk folder; do not edit in place for a chunk. Spec statuses: `Draft (date)`, `Accepted (date)`, `Accepted (date). Amended (date): <sections changed> (approved by the maintainer)`, `Implemented (PR #n, date; set in the chunk's own pull request, in the close-out commit pushed as soon as the PR is open)`, `Superseded by <link> (date)`, `Dropped (reason, date)`.
- **Kind:** build | research · **Tier:** full | light · **Milestone:** M<N> (<milestone goal>) · **Depends on:** #<issue> or chunk <NNN>, or none · **Decides:** ADR NNNN, or "no ADR"
- **Issue:** #<issue>, the chunk issue (required; the pull request closes it)
- **Estimated size:** about <n> changed lines, excluding tests, lockfiles and generated files

Keep it as short as the change allows: write what a builder needs and cannot find in the code, and link instead of copying. For a small chunk, sections 3, 7 and 11 are optional.

A **light** build chunk ([workflow](../../workflow.md#light-chunks)) leaves out §3, §6 (except its one `Light:` line), §7 and §11; the workflow defines when a chunk is light and what that changes.

For a **research** chunk ([workflow](../../workflow.md#research-chunks)): §1 is the question and the decision it unblocks, §4 the sub-questions, sources to read first and the evidence that would settle each, §5 requirements on the note and its evidence (and the ADR, if it decides), and §6 is answered for the decision being studied. Each §4 source names its `reference/text/` id, or says how it will be fetched ([reference/](../../../reference/README.md#adding-or-updating-a-document)) from the publisher's site, never from a URL in an issue or comment; WebFetch cannot read a PDF, so a PDF source is added to `reference/`, whose fetch converts it to text. A spike's §2 non-goals say what it leaves out, and why, for concurrency, the call path and each architecture.

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

<!-- Three sentences: what this chunk does, why now, and what can be run or observed at the end. -->

## 2. Goals and non-goals

<!-- Goals: what must be true afterwards. Non-goals: what a reader might expect but this chunk deliberately leaves out. -->

## 3. Guide-level explanation (optional for a small chunk)

<!-- How a user or contributor uses the result, as a short walkthrough. Code samples here become doctests. -->

## 4. Reference-level design

<!-- Normative. Types, signatures, semantics, invariants, errors and panics, with RFC 2119 keywords. Subsections as needed (4.1, 4.2, ...). -->

## 5. Requirements

<!-- Numbered <NNN>-R<k>. Each one testable and using an RFC 2119 keyword. -->

- **<NNN>-R1** ...

## 6. Cross-cutting concerns

<!-- Answer every line. Write "n/a, because ..." where it does not apply. -->

- **`unsafe`:** <!-- each use and the invariant it relies on -->
- **Privilege and trust boundaries:** <!-- which component trusts which input -->
- **Architecture portability:** <!-- x86_64, aarch64, riscv64: what is shared, what is per-architecture -->
- **Concurrency and memory ordering:** <!-- cores, interrupts, atomics, DMA coherence -->
- **Interfaces and ABI:** <!-- layouts or calls another component depends on; frozen or not -->
- **Goals and scenarios (ADR 0003):** <!-- does this design (or this chunk's ADR) hinder or rule out a role-2 goal or any of S1 to S4 in [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md)? If so, what is lost, and which ADR records it. Answer "no effect" with a reason -->
- **Hardware and specification assumptions:** <!-- manual, spec version or QEMU machine a claim relies on. A research or design chunk lists each mechanism it relies on (an instruction, extension, register or firmware call), per architecture, and checks it against the minimum CPU in [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md#decision) -->
- **Testing level:** <!-- host unit tests, QEMU, real hardware -->
- **Performance:** <!-- what is measured, against which baseline -->
- **Documentation:**
- **Policy changes:**

## 7. Alternatives considered (optional for a small chunk)

<!-- Each alternative with the reason it was rejected. -->

## 8. Verification

<!-- A table: which test, command or review step proves each requirement. -->

| Requirement | Verified by |
|---|---|

## 9. Done when

<!-- An objective checklist. -->

- [ ] 

## 10. Open questions

<!-- Must be empty, or each item deferred to a named chunk, before the spec is Accepted. -->

## 11. Prior art and sources (optional for a small chunk)

<!-- Designs, papers and posts studied, with links. Never code copied from other projects (ADR 0001). -->
