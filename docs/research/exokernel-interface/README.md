# The exokernel interface: names, resources, domains and calls

Status: Reference: not a decision (2026-12-07); the decision is [ADR 0007](../../adr/0007-exokernel-interface.md).

> **Provenance.** Written on 2026-12-06 by `researcher` agents for [#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6) from primary sources: the seL4 Reference Manual 17.0.0, the exokernel (SOSP 1995), Xok/ExOS (SOSP 1997), Barrelfish (SOSP 2009) and scheduler activations (ACM TOCS 1992) papers, each read on 2026-12-06 and 2026-12-07 and cited by section, and the specifications in `reference/text/`, cited by document id, version and section. "Measured here" means a command was run on the maintainer's machine (Apple M4 Pro) and its output is in the chunk's [log.toml](../../chunks/014-exokernel-interface/log.toml) under 2026-12-06 or 2026-12-07, named by the entry's first words. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. The seed conversation ([transcript](../sources/gemini-architecture-conversation.txt)) is cited in part A as the names it replaces, and elsewhere only through the notes derived from it; it is an idea source, not evidence, and none of its code or text is reused ([ADR 0001](../../adr/0001-licence-and-originality.md)). Engler et al. 1995 is cited by the page numbers printed on the pages of the copy at <https://pdos.csail.mit.edu/6.828/2008/readings/engler95exokernel.pdf>, which match its PDF page numbers (1 to 16; checked on 2026-12-07, log "decision Engler page numbers"). No code from the systems compared is reproduced. The note records options; the decision is an ADR's.

## When this applies

- A section label in ADR 0007, the capability-model spike, a log entry or another note (for example C.3 or G.3) names where a claim is argued: find the label in the table below and open only that file.
- You implement or review the interface in M3 or M4 and need the evidence for a decision, the options it was weighed against, or what is left open.

## How to read it

The note is one file per part, A to L (parts F and G are three files each, because they are large). Section labels (A.1 to L.6) are stable: other documents cite them, so a label is never renumbered and always lives in the file the table gives. Read the smallest thing that answers the question:

- **What was decided and what is open:** [ADR 0007](../../adr/0007-exokernel-interface.md), then J.8 in [`j-devices.md`](j-devices.md) (the open list) and [`items-and-verdicts.md`](items-and-verdicts.md) (every item assigned to #6 and the verdicts on H1, H2 and H3).
- **One part in a few lines:** its closing "in one sentence each" section (C.8, E.8, F.10, G.9, H.8, I.9, J.7).
- **The argument or the sources:** the section itself. G.3 alone is about 39 KB, the largest single section.

## Contents

| File | Sections | What it covers |
|---|---|---|
| [`a-names.md`](a-names.md) | A.1 to A.2 | The glossary, and each name in the transcript with its replacement |
| [`b-resources.md`](b-resources.md) | B.1 to B.7 | What the core multiplexes and how each resource is named; cores and time; what a domain is (H3) |
| [`c-capabilities.md`](c-capabilities.md) | C.1 to C.8 | Capability representation, rights, derivation and deletion, authority at boot, kernel memory supplied by the caller, CPU-time accounting |
| [`d-domain-structure.md`](d-domain-structure.md) | D.1 to D.6 | The domain tree (H1): the options, measures, verdict, creating a child, routing and the fallback |
| [`e-revocation.md`](e-revocation.md) | E.1 to E.8 | Revoke in bounded restartable steps, derives during a revoke, destroying a domain, what a domain is told |
| [`f1-register-convention.md`](f1-register-convention.md) | F.1 to F.2 | The entry instruction and register convention per architecture, and independence from the entry instruction |
| [`f2-operations.md`](f2-operations.md) | F.3 to F.5 | Naming a capability in a call, the operations and their errors, results and long calls |
| [`f3-batching-and-validation.md`](f3-batching-and-validation.md) | F.6 to F.10 | Batching, validating what a guest passes, the ABI version and probe, fit against S1 to S4 |
| [`g1-delivery.md`](g1-delivery.md) | G.1 to G.2 | What reaches a domain, and ring, upcall or polling delivery |
| [`g2-event-queue.md`](g2-event-queue.md) | G.3 | The event queue and the event record: layout, ordering protocol, per-architecture atomics |
| [`g3-faults-and-blocking.md`](g3-faults-and-blocking.md) | G.4 to G.9 | Deferring events, faults and where the handler resumes, a full queue, blocking and wait |
| [`h-messages.md`](h-messages.md) | H.1 to H.8 | Messages between domains: the options, the typed-message test case, notify, what the core admits, verdict on H2 |
| [`i-cores.md`](i-cores.md) | I.1 to I.9 | Per-core names and state, what the interface must not assume about one core, TLB invalidation, tables across cores |
| [`j-devices.md`](j-devices.md) | J.1 to J.8 | Device sharing, DMA and the IOMMU, leakage, firmware, the nine interposition questions, and J.8, what is left open for ADR 0007 |
| [`k-fit.md`](k-fit.md) | K.1 to K.3 | Fit against S1 to S4, role 2 and trusted roles; the verification costs; the cost of changing each decision later |
| [`l-end-to-end.md`](l-end-to-end.md) | L.1 to L.6 | End to end: boot, a microkernel guest, M4's typed message, the interposition point, a later compatibility domain, and the findings |
| [`items-and-verdicts.md`](items-and-verdicts.md) | items 1 to 32, verdicts | Every item assigned to #6 with its sections and outcome, and the verdicts on H1, H2 and H3 |

## Conventions

- Each file has its own status line and links back here; relative links are written from this directory.
- A fact stated in one part and repeated in another (a call's errors in F.4 and the ADR's table, a limit in a part's closing sentences) is kept in step by hand; after a change, search every file here and the ADR for the other places.
