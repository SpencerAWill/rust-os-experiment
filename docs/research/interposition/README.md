# Interposition: where the interposition point sits, and which feature comes first

Status: Reference: not a decision (2026-12-11); the decision is [ADR 0009](../../adr/0009-interposition-placement-and-first-feature.md).

> **Provenance.** Written from 2026-12-11 by `researcher` agents for [#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7), from the specifications in [`reference/text/`](../../../reference/README.md), cited by document id, version and section (`intel-sdm` 325462-093; `amd-apm` 4.11; `arm-arm` DDI 0487 M.d; `riscv-isa-manual` 20261127), from the accepted ADRs and the notes they rest on, and from primary sources fetched by each part, named where they are first cited. Web searches and fetches are listed in the chunk's [log.toml](../../chunks/016-shim-placement/log.toml), by date and entry. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. A claim from a manual section with no feature gate is labelled an architectural argument. The seed conversation and the notes derived from it ([interposition-seed](../interposition-seed.md)) are idea sources, not evidence, and none of their code or text is reused ([ADR 0001](../../adr/0001-licence-and-originality.md)). The note records options; the decision is an ADR's.

## When this applies

- You plan or review M3's entry code or M5's interposition features, and need what crosses the trap boundary, where the interposition point sits, or what the first feature is and why.
- A section label (A.2, D.4) in ADR 0009, a log entry or another note names where a claim is argued: find the label in the table below and open only that file.

## How to read it

Interposition is the project's name (formerly "shim") for the place where calls, faults and events crossing between a domain and the core can be observed, changed or refused ([ADR 0004](../../adr/0004-privilege-model.md), decision 5); part F decided the name. Part E is written before part D, because D's choice depends on what the trace can claim. Section labels are stable: other documents cite them, so a label is never renumbered and always lives in the file the table gives.

## Contents

| File | Sections | What it covers |
|---|---|---|
| [`a-what-crosses.md`](a-what-crosses.md) | A.1 to A.6 | What the interposition point sees at the trap boundary; what enters a domain without a crossing on x86_64, aarch64 and riscv64, which control withdraws each, and which the per-domain counter setting withdraws |
| [`b-placement.md`](b-placement.md) | B.1 to B.6 | Inside the core, forwarded to a less privileged domain, or below the core: what each sees, cost per crossing, trust, what each makes testable, and which the evidence supports |
| [`c-candidates.md`](c-candidates.md) | C.1 to C.7 | The candidate features, what each needs from the interface, costs a domain that does not use it, how it is tested and which scenarios it helps; the outside-the-core baseline (QEMU); hardware trace assists; the interposition-seed table re-checked |
| [`e-completeness.md`](e-completeness.md) | E.1 to E.7 | Random numbers, settings that change at run time, several cores: what the trace can and cannot claim, a proposed decision, owner and default for each, and the interface items they need |
| [`d-first-feature.md`](d-first-feature.md) | D.1 to D.12 | The first feature (a crossing trace with fault injection recorded in it) against the criteria, what it does not do, its controls, the trace sink and its lifetime, the composition rule, the record format, what the sink exposes, the rights, timing, and the interface items with F.8's probe |
| [`f-name.md`](f-name.md) | F.1 to F.6 | Whether "shim" stays: the names in the literature, a count of this repository's uses of "shim" and "interposition", the collision with the compatibility adapters, the mechanism forwarding and compatibility share, and a proposed name for ADR 0009 |
| [`g-m5-inherits.md`](g-m5-inherits.md) | G.1 to G.5 | What M5 inherits and what compiles out; what M3 reserves (the hook's places in the trap and call path, the settings field's place in the domain), each additive; the M5 chunk list and what each needs; what M3 must answer first |

## Conventions

- Each part has its own status line and links back here; relative links are written from this folder.
- A fact stated in one part and repeated in another is kept in step by hand; after a change, search every file here, ADR 0009 and the notes it cites for the other places.
