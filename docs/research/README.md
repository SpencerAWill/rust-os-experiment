# docs/research/

Status: Living (2026-12-06). Research notes: what was surveyed, what it suggests, and what is still open. **Not decisions**: decisions are ADRs in [`../adr/`](../adr/README.md).

Research notes are history, not required reading. For how the system works now, start at the [book](../../book/README.md).

## When this applies

- You plan or run a research chunk ([workflow](../workflow.md#research-chunks)): read the notes it builds on, and write its note here.
- A spec or ADR relies on a claim: check the claim's source here first.

## Contents

- [`open-questions.md`](open-questions.md): the ranked questions M1 answers, each mapped to its chunk, and who answers each open question in `goals-and-hardware/`. **Start here.**
- [`goals-and-hardware/`](goals-and-hardware/README.md): what the exokernel is for, the decisions that would be expensive to reverse, and the hardware the design may assume.
- [`architecture-landscape.md`](architecture-landscape.md): kernel architectures and design ideas surveyed, which ones conflict, exokernel versus hypervisor, and "layers" versus planes.
- [`interposition-seed.md`](interposition-seed.md): the interposition layer between a hypervisor and the exokernel: candidate features, claimed costs, names, and the proposed placement.
- [`toolchain-and-boot.md`](toolchain-and-boot.md): bootloaders, targets, how far down Rust reaches, testing on the M4 Pro, and the documents an OS needs.
- [`dev-environment.md`](dev-environment.md): the host tools, QEMU on the M4 Pro (smoke boots, HVF nested virtualisation, the x86 VT-x gap), ground-truth sources and second emulators, as measured for M0.1.
- [`privilege-model/`](privilege-model/README.md): where the exokernel core and its guests run on x86_64, aarch64 and riscv64 (kernel mode versus virtualization mode), what QEMU on the M4 Pro shows, prior work and the fit against the goals.
- [`boot-path/`](boot-path/README.md): how the core gets control on x86_64, aarch64 and riscv64 (Limine, UEFI, a bare executable under QEMU), what firmware hands over, compiler targets and channel, linker scripts and images, and what the boot-path spike showed; decided by [ADR 0005](../adr/0005-boot-path-and-toolchain.md).
- [`testing-and-unsafe/`](testing-and-unsafe/README.md): how the core's `unsafe` is confined and checked (practice in Asterinas, Tock, Theseus and Redox, rustc and Clippy lints, the lint shape) and how kernel code is tested and debugged; the evidence for #5.
- [`exokernel-interface/`](exokernel-interface/README.md): the interface the core offers guests: names, the resources it multiplexes, capabilities and revocation, the call convention and operations, events and messages, cores, devices and interrupts, and how it fits the scenarios; the evidence for #6, decided by [ADR 0007](../adr/0007-exokernel-interface.md). One file per part (A to L), indexed by its README.
- [`interleavings/`](interleavings/README.md): whether ADR 0007's destroy, revoke, derive and notify rules hold when two or three cores run them at once, from a host-run model that enumerates schedules; the evidence for #93, decided by ADR 0012. Parts a to c, indexed by its README.
- [`interposition/`](interposition/README.md): where the interposition point sits and which feature comes first: what crosses the trap boundary, placement, candidate features, completeness of a trace, the first feature, the name and what M5 inherits; the evidence for #7, decided by [ADR 0009](../adr/0009-interposition-placement-and-first-feature.md). One file per part (A to G), indexed by its README.
- [`crate-layout/`](crate-layout/README.md): how crates and the workspace are laid out for several binaries and targets: how comparable kernels divide into crates, workspace mechanics, the units, the seam between logic and hardware, where `unsafe` is confined, and what M2 creates; the evidence for #8, decided by [ADR 0010](../adr/0010-crate-and-workspace-layout.md).
- [`external-crates/`](external-crates/README.md): whether the core's and the guests' crates may depend on crates from outside the workspace: how comparable kernels treat external crates, the candidates M2 would use, what `cargo deny` can enforce, the admission rule and its fit; the evidence for #109, decided by [ADR 0011](../adr/0011-external-crate-dependencies.md). One file per part, indexed by its README.
- [`workflow-measurement/`](workflow-measurement/README.md): what the chunk workflow cost and caught over chunks 010 to 023: reviewer runs, estimated review batches and findings by reviewer kind, tokens, context growth, the maintainer's waits, `cargo xtask ci` time and escapes, and a recommendation on #71 items 3, 5 and 10; the evidence for #135. One file per part, indexed by its README.
- [`xtask-audit/`](xtask-audit/README.md): every `cargo xtask` command assessed (options, execution, tests, documentation), a keep, delete or replace verdict on each custom check, ranked recommendations and verdicts on the open `xtask` issues; the evidence for #319, no ADR. One file per command group, indexed by its README.
- [`compatibility.md`](compatibility.md): ways to run existing software, from WASI to a Linux domain.
- [`realities-checklist.md`](realities-checklist.md): the problems that stall OS projects, as a checklist for specs.
- `sources/`: raw source material. [`gemini-architecture-conversation.txt`](sources/gemini-architecture-conversation.txt) is the original conversation the seed notes came from (the maintainer's questions start with `>`); it is model output, unverified, and its code is not reused.

## How research becomes a decision

1. A question gets a `research` issue and an M1 (or later) chunk of kind `research`.
2. The chunk writes or extends a note here, every claim cited, and reviewed by `review-sources`.
3. If it decides something, the same pull request adds an ADR that cites the note.

The six seed notes above came from one AI conversation and carry its provenance line; M1.7 checked some of their claims. A research chunk that checks a claim replaces it with the cited version, or marks it wrong in the note's Corrections section.

## Size

A note over about 40 KB or 400 lines is a folder with a `README.md` index (a table from section label to file) and one file per part; a part that grows past about 25 KB is split at a section boundary, except a section with no subsections, which stays one file whatever its size (G.3 in `exokernel-interface/`, §2 in `goals-and-hardware/`). [`exokernel-interface/`](exokernel-interface/README.md) is the example. One large file costs every reader and reviewer its whole length. The older notes above this size (`goals-and-hardware/`, `boot-path/`, `privilege-model/`, `testing-and-unsafe/`) were split in chunk 015 (#91).
