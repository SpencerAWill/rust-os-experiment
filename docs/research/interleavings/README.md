# Do ADR 0007's destroy, revoke, derive and notify rules hold under interleavings?

Status: Reference: not a decision (2026-12-22); the decision is [ADR 0012](../../adr/0012-capability-table-serialisation.md).

> **Provenance.** Written on 2026-12-21 by a `researcher` agent. The question is whether four rules of [ADR 0007](../../adr/0007-exokernel-interface.md) that were decided by argument (the capability table's derive and delete, revocation in steps, destroying a domain, and the notify word with its ring) still hold when two or three cores run them at once. The evidence is a host-run model, [`spikes/interleavings/`](../../../spikes/interleavings/README.md), that enumerates every schedule of small programs. Statements about the model are made from reading its source in `spikes/interleavings/src/`. Statements about ADR 0007 and the note [`exokernel-interface/`](../exokernel-interface/README.md) cite the section. Statements about a specification cite the document id, version and section in [`reference/`](../../../reference/README.md#citing-a-specification). Nevill's thesis was fetched from the publisher's site on 2026-12-21 and read as text; each citation says what was read. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified here* and what was tried. "Measured here" means a command was run and its output is in an attachment of the chunk (`docs/chunks/030-adr-0007-interleavings/attachments/`) or the commit is named. No code from the systems compared is reproduced.

## When this applies

- You are about to build the capability table, its locks or its reclamation point (M3), and need to know what was and was not checked about concurrent use.
- A document says a property holds "for the model's bounds": the bounds and what they leave out are in [`a-model.md`](a-model.md).

## How to read it

Read the smallest thing that answers the question.

| File | Sections | What it covers |
|---|---|---|
| [`a-model.md`](a-model.md) | a.1 to a.8 | The properties Q1 to Q7, what the spike models and leaves out, the bounds per property and what they do not cover, the weak-memory claims left unverified, and why multicore structure C is not modelled |
| [`b-results.md`](b-results.md) | b.1 to b.7 | The two runs and their bounds, one verdict row per property, structure, reclamation point and lock mode, every counterexample with its schedule, and what the bounds leave out |
| [`c-choice.md`](c-choice.md) | c.1 to c.8 | The structure and reclamation point the evidence supports by the choice rule, the fairness reading, lock acquisitions per call, S1 to S4, the ADR 0007 items that need a change and those that do not, and what would reopen it |

Part a says nothing about whether any property holds; the verdicts and the choice are in b and c, which are in the same status.

## Conventions

- Section labels `a.1` and so on are stable once cited; parts b and c use `b.` and `c.`.
- A property is named **Q1** to **Q7**. These are this note's own names, not the capability-model spike's P1 to P6 ([`spikes/capability-model/`](../../../spikes/capability-model/README.md)).
- *D* is the number of descendants of the revoke target when the revoke starts (ADR 0007 and note E.4 write it *N*; here *N* is only the notify attempt limit). *B* is the revoke budget, the units one call does.
