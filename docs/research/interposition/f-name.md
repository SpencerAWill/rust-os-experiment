# F. The name

Status: Reference: not a decision. A part of [the interposition note](README.md).

The question: does "shim" stay as the name of the place where a domain's crossings can be observed, changed or refused? This part gives the names other work uses for that place, counts this repository's uses of "shim" and "interposition", sets out the collision with the compatibility adapters of the [roadmap](../../roadmap.md)'s "Later" row, and shows that forwarding and compatibility share one mechanism. No document is renamed here; a rename is ADR 0009's to record and a later chore's to apply.

Sources new to this part, each read on 2026-12-11 (log "part F" entries): Jones, "Transparently Interposing User Code at the System Interface", WWOS-3, April 1992, read as its [abstract on the CMU Mach project's pages](https://www.cs.cmu.edu/afs/cs/project/mach/public/www/doc/abstracts/interpossys.html), and the [Microsoft Research listing](https://www.microsoft.com/en-us/research/?p=327302) of its SOSP 1993 successor, "Interposition agents: transparently interposing user code at the system interface" (ACM, DOI 10.1145/168619.168626), cited together as "Jones"; Microsoft's ["Compatibility Fixes for Windows 10, Windows 8, Windows 7, & Windows Vista"](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/deployment/compatibility/compatibility-fixes-for-windows-8-windows-7-and-windows-vista), an archived page in Microsoft Learn's previous-versions section (the canonical URL the page names; updated 2024-08-15; read on 2026-12-11), cited as "Windows compatibility fixes"; Unikraft's ["Syscall Shim Layer"](https://unikraft.org/docs/internals/syscall-shim) (no version or date on the page); and the [`README.md`](https://github.com/rhboot/shim/blob/2aabbaaf9b68605b0d52455c2fc50fe8fb36ac35/README.md) of rhboot/shim at commit `2aabbaaf9b68`. Fluke, NOVA, rr, the Linux tracepoints document and seccomp are cited as in parts B and C. The [shim-layer](../interposition-seed.md) note's list of names comes from the seed conversation and is not evidence.

## F.1 The names in the literature

| Name | Where | What it names |
|---|---|---|
| **Interposition**, **interposition agent** | Jones: a toolkit for "interposing user code between clients and instances of the system interface", which "helps enable new interposition agents to be written"; its examples include "system call tracing tools" and "emulators for other operating system environments" | Code placed between a program and the system interface, to observe or change its calls |
| **Interposition**, **nester** | Fluke: "selective interposition on communication channels" (§1); its interposing processes, "which we call nesters" (§1); §6.2 is titled "Overhead of Interposition" | A parent process that interposes on its children's IPC channels, not on their kernel calls (§4.2): like the forwarded placement (B.1) in sitting in a parent, unlike it in what it intercepts |
| **Interposes** | NOVA: "a software abstraction layer that interposes between the hardware and the hosted operating systems" (§2) | The virtualization layer, below the guest: the below placement (B.1) |
| **System call interposition** | seccomp: "time-of-check-time-of-use (TOCTOU) attacks that are common in system call interposition frameworks" | A field of sandboxing tools |
| **Interception** | rr: "an in-process system-call interception technique" (§1, contributions) | A recorder's capture of system calls |
| **Hook**, **probe** | tracepoints: "A tracepoint placed in code provides a hook to call a function (probe) that you can provide at runtime" ("Purpose of tracepoints") | The code point and the function attached to it |
| **Shim** | Windows compatibility fixes: "This shim ignores the rounding control request to support applications relying on old behavior" (IgnoreFloatingPointRoundingControl); Unikraft: "The system call shim layer (lib/syscall_shim) provides Linux-style mappings of system call numbers to actual system call handler functions"; rhboot: "shim, a first-stage UEFI bootloader" | A compatibility adapter (Windows, Unikraft), or a boot loader (rhboot) |

No source found uses "shim" for a point that observes, changes or refuses a program's calls. A web search for that use returned papers that say "interposition" or "interposer", and two compatibility layers named "shim" (log "part F" web searches). *Unverified* that no such use exists: one search engine was tried, and ACM and USENIX proceedings were not searched directly.

## F.2 The names in this repository

Counted at commit `50d987c2abd6b90a5f6b19d448d52c481f3bf540` with a clean tree, before this part was written (measured here, log "part F count of uses"). `grep -rniI shim docs/ README.md | wc -l` printed **174** matching lines (217 occurrences); the same for `interposition` printed **183** lines (208 occurrences). `git grep` at that commit gives the same numbers, so the count can be re-run after the tree changes.

| Where | Lines with "shim" | Lines with "interposition" |
|---|---|---|
| `README.md` | 2 | 1 |
| `docs/adr/` (ADRs 0003, 0004, 0006, 0007 for "shim") | 6 | 3 |
| `docs/roadmap.md` | 2 | 2 |
| `docs/research/interposition/` (parts A to E and the index) | 39 | 35 |
| the rest of `docs/research/`, the transcript excluded | 34 | 73 |
| the transcript, `docs/research/sources/` | 17 | 3 |
| `docs/chunks/` (specs, plans and logs) | 74 | 66 |
| **Total** | **174** | **183** |

What the uses mean (measured here, log "part F senses"):

- **The interposition point, almost always.** Of the 174 lines, 44 contain "shim" only inside a name: `shim-layer` (44 occurrences), `shim-placement` (9) and `exo-shim` (10). The lines in `README.md`, the ADRs, the roadmap and the research notes were read one by one, and the chunk documents and the transcript were searched for the words compatibility, driver, adapter, rump and translation beside "shim"; every line found names the interposition point, the shim-layer note or this chunk, except the four below.
- **Other senses, four lines.** [realities-checklist](../realities-checklist.md) reuses drivers "through a shim (NetBSD rump kernels, DDEKit)"; the transcript speaks of a "Binary Translation Shim", "Linux driver shims" and compatibility as a "translation shim". So the seed conversation that introduced the word already used it for three things.
- **"Interposition" is already the accepted name in the interface.** ADR 0007 lists "when interposition settings may change" for #7 ([ADR 0007](../../adr/0007-exokernel-interface.md), "What is left open"), and the note it rests on holds those settings in the domain ([`j-devices.md`](../exokernel-interface/j-devices.md) J.5 question 2); ADR 0004 gives up "virtualization exits as an interposition mechanism" until option B ([ADR 0004](../../adr/0004-privilege-model.md), Consequences); the roadmap's M5 row is titled "Shim" with the goal "The first interposition features at the trap boundary, enabled per domain"; GitHub's milestone M5 is described as "Shim" (log "part F GitHub state").
- **Accepted ADRs use "shim" as a component's name.** ADR 0003 lists "the shim" among what the project builds; ADR 0004 decision 5 places "the shim"; ADRs 0006 and 0007 name #7 as "the shim".

## F.3 The collision with the compatibility adapters

The roadmap's "Later" row plans "Compatibility adapters (WASI first, per the research)" ([roadmap](../../roadmap.md), "Later milestones"). Outside this project, "shim" mostly names exactly that: Windows calls each of its compatibility fixes a shim ("specified in the shim command line", FailRemoveDirectory; F.1), and Unikraft's shim maps Linux system call numbers to its own handlers (F.1). The same word also names a first-stage UEFI boot loader that validates and starts a second-stage one (rhboot, F.1). *Reasoning:* if the interposition point keeps the name, a reader who knows either outside use will take "the shim" for the compatibility layer, and the two are hard to tell apart in this design, because they use the same mechanism (F.4).

## F.4 Forwarding and compatibility share a mechanism

- **In the interface.** The forward-all flag "serves a compatibility domain whose own system call numbers overlap the core's": every call the domain makes goes to its handler as a **child call** event, and the core executes none ([`f3-batching-and-validation.md`](../exokernel-interface/f3-batching-and-validation.md) F.8). A compatibility domain uses it for a Linux personality ([`l-end-to-end.md`](../exokernel-interface/l-end-to-end.md) L.5), and a forwarded shim domain uses the same flag, the same **child call** and **child fault** events and the same **write context** and **resume** (L.4; [`b-placement.md`](b-placement.md) B.1, B.6).
- **In the literature.** Jones names "emulators for other operating system environments" beside "system call tracing tools" as uses of one toolkit; Fluke groups "System call emulation, interposition, and stacking" as ways "to virtualize the activity of a process by interposing special software modules between an application and the actual OS" (§2.2). A Windows compatibility fix can even do what fault injection does: FailRemoveDirectory "fails calls to RemoveDirectory()" (Windows compatibility fixes).
- **What differs is the purpose.** *Reasoning:* interposition observes, changes or refuses calls made to the core's own interface, and the domain would behave the same without it, apart from injected faults it must already handle (D.3); compatibility answers calls made to a foreign interface the core does not implement, and the domain cannot run without it. Inside the core, the in-core interposition point of B.6 sees every crossing; a compatibility domain exists only as a forwarded handler. Naming the purpose, not the mechanism, keeps the two apart.

## F.5 Proposed for ADR 0009

*Reasoning,* from F.1 to F.4:

- **Decision:** the name is **interposition**. The place in the core is the **interposition point**; the per-domain policy keeps ADR 0007's name, **interposition settings**; M5 builds **interposition features**. "Shim" is retired as a name for any of them.
- **The compatibility side keeps its own names,** **compatibility domain** and **personality domain**, already used in L.5 and the [compatibility](../compatibility.md) note; "shim" is not given to them either, so the word has no meaning in this project's living documents.
- **Names weighed and not proposed:** **monitor**, because NOVA's "virtual-machine monitors" are user-level components above its microhypervisor (NOVA §2), and QEMU already has a "QEMU monitor" (replay.rst, "Snapshotting"); **interception**, because it names capture, not refusal or change; **hook** or **probe**, because they name the code point, which part G uses in that sense, not the policy; **nester**, because it names Fluke's channel-interposing parent processes, closest to the forwarded placement and unlike the inside one.
- **What a rename touches** (measured here, F.2; for the chore R8 of the spec describes): the 44 lines outside this note, `docs/chunks/` and the transcript at the commit above (83 with the note's own 39, F.2's table), of which 6 are in accepted ADRs; the file name `shim-layer.md` and the links to it; the roadmap's M5 title and GitHub's milestone M5 description. *Reasoning:* chunk folders, their logs and the transcript are records of what was said at the time and stay as written; whether accepted ADRs are edited or annotated is the chore's to settle under the ADR rules.
- **When.** *Reasoning:* before #8 names the crates, so that no crate, module or Cargo feature is named "shim" and then renamed.

## F.6 Part F in one sentence each

- **Literature:** the field's name is interposition (Jones 1992, Fluke 1996, seccomp), and "shim" is used for compatibility adapters and a boot loader, not for an interposition point (F.1).
- **This repository:** 174 lines use "shim" and 183 use "interposition" at `50d987c2abd6b90a5f6b19d448d52c481f3bf540`; ADR 0007 already says "interposition settings" (F.2).
- **Collision:** "shim" outside means the compatibility adapters the roadmap plans for later (F.3).
- **Shared mechanism:** forwarding and compatibility use the same forward-all flag and child-call path, and differ in purpose (F.4).
- **Proposal:** rename to interposition, keep compatibility domain for adapters, apply the rename in a chore before #8 names crates (F.5).
