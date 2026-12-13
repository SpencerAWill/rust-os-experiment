# The interposition point (the seed note)

Status: Reference: not a decision (2026-11-17). Superseded in part (2026-12-11) by the [interposition note](interposition/README.md) and [ADR 0009](../adr/0009-interposition-placement-and-first-feature.md): placement, first feature and name are decided there; this file stays as the seed.

> **Provenance.** Distilled on 2026-11-17 from a conversation the maintainer had with an AI model (Google Gemini) in November 2026 ([transcript](sources/gemini-architecture-conversation.txt)), rewritten in our own words. Nothing here is verified unless a source is cited; the conversation cited none. Code from the conversation is not reused ([ADR 0001](../adr/0001-licence-and-originality.md)). Research chunks check these claims before a decision relies on them.

## The idea

A layer between a Ring −1 hypervisor and the exokernel (the conversation called it "Layer −0.5") that shapes what the exokernel sees of the hardware: time, faults, trust or topology. It would not be called a kernel: the usual names are **monitor** (security or reference monitor), **interposition point** or **VMM extension**, **interposition layer**, **paravirtualization interface**, **fabric**, and occasionally **nanokernel** or **picokernel**.

## Candidate features and the costs claimed for them

| Feature | What it does | Claimed cost (unsourced) |
|---|---|---|
| Deterministic record and replay | Logs every nondeterministic input (interrupts, DMA arrivals, timestamps, hardware random numbers) so a run can be replayed, rewound or forked | Moderate, 10-30 %, from frequent exits |
| Chaos and fault injection | Drops packets, flips bits, stalls interrupts, kills cores, to harden error paths | Not stated; debug-only |
| Capability firewall | Checks every mapping and DMA command against what the domain was granted | Not stated |
| Confidential-compute veil | Memory encryption and attestation so hypervisor and exokernel cannot read each other (as Intel TDX, AMD SEV-SNP, Arm CCA do) | Very low, 1-5 % |
| Disaggregation | Makes memory or devices on other machines (CXL, RDMA) look local (as LegoOS, Popcorn Linux) | Low to moderate, 2-15 % |
| Live mirroring | Copies CPU state and dirty pages to a standby machine (as Remus, COLO) | High, 20-50 % |
| ISA translation | Runs the exokernel for one architecture on another | Moderate to high, 15-40 % |
| Energy or thermal governor | Reshapes the cores exposed by temperature or power | Not stated |

The rule of thumb offered: cost comes from **exits** (each a few hundred to a few thousand cycles, unsourced). A layer that sets up page tables and IOMMU rules once and then talks over shared rings costs little; one that intercepts every allocation, tick or register read costs a lot. Heavy features are for debugging and should compile out.

## Proposed placement

The conversation's final proposal: not a separate binary, but a crate (`exo-shim`) compiled into the exokernel, sitting where traps, interrupts and exokernel calls cross between the hardware and the domains:

- every crossing goes through a Rust trait in the interposition point;
- features are Cargo features (`time-travel`, `chaos-inject`, `strict-firewall`), so disabled ones compile to nothing;
- policies are **per domain**: a stable microkernel gets the firewall and pass-through interrupts; an experimental one gets recording and fault injection;
- it works on abstract events (exokernel calls, events, frame ranges), not registers, so it is written once for all three architectures.

## Open

- If the interposition point lives inside the exokernel, it is an interposition point of the exokernel, not a layer between a hypervisor and the exokernel. Whether a real separate layer (for example at EL2 under an EL1 exokernel) is worth having is part of [#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7). [ADR 0004](../adr/0004-privilege-model.md) (#3) put the exokernel at EL1, so such a layer would need EL2 and stay optional ([privilege-model §7.3](privilege-model/7-fit-against-the-goals.md#73-decision-criteria-applied)).
- Which nondeterministic inputs exist on each architecture and under QEMU, and whether replay is possible without the virtualization extensions. Answered in part by M1.7 ([goals-and-hardware](goals-and-hardware/README.md) §4 *Interposition*, §5): rr records user processes with no virtualization (rr §1, §2), and time reads can be trapped at user level on all three architectures, but random-number instructions cannot be trapped there on x86_64 or aarch64; QEMU's own record and replay covers all three architectures under TCG only (`docs/system/replay.rst`, QEMU 11.1.3). The rest is [#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6)'s *Interposition* questions.

## Corrections

- All percentages above come from the conversation without sources.
- Checked in M1.7: record and replay's cost depends on the workload, not a fixed 10-30 %. SMP-ReVirt measured about 12 % or less on one CPU and up to 8.7 times slower on two, from sharing rather than exits (SMP-ReVirt §4.3); XenTT measured 5.6 % on CPU-bound work and Apache at about 69 % of unmodified Xen (XenTT §5.2; [goals-and-hardware](goals-and-hardware/README.md) §4 *Interposition*, §6).
- Checked in M1.7: the list of inputs for record and replay omits interaction between cores, the dominant cost on several CPUs (SMP-ReVirt §2, §2.2; rr §2.6).
- Checked in M1.7: of the confidential-compute examples, Arm CCA's RME is specified but no product with it was found, and SEV-SNP and TDX were not found on the client parts examined ([goals-and-hardware](goals-and-hardware/README.md) §3.2, §3.3).
- Checked for #7 ([interposition/](interposition/README.md)): the placement above, a trait inside the core at the trap boundary, is the one the evidence supports ([b-placement.md](interposition/b-placement.md) B.6); "layer −0.5" and "between a hypervisor and the exokernel" are wrong for it, since it is an interposition point inside the core, and "shim" is retired for "interposition" ([f-name.md](interposition/f-name.md) F.5). Fault injection with a crossing trace, not record and replay, is the first feature ([d-first-feature.md](interposition/d-first-feature.md) D.1); the claimed costs stay unsourced except where [c-candidates.md](interposition/c-candidates.md) C.6 re-checked them.
