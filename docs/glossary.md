# Glossary

Status: Living (2026-12-24). Terms the project's documents define, one bullet each, with the document that is authoritative for it. Where this page and that document differ, the document wins.

## When this applies

- You meet a term in a chunk summary, spec or ADR and want its meaning.
- You write a chunk summary: link a term here on first use ([chunk template](chunks/_template/summary.md)).

## Contents

- **ADR:** an architecture decision record, one short file for a decision that is hard to reverse, with a status line; a later ADR supersedes an earlier one rather than rewriting it. [Conventions](README.md#conventions).
- **Capability:** an unforgeable reference to physical memory, processor time, an interrupt or device registers, held in a table with rights, and passable to another domain only in a weaker form. [ADR 0007](adr/0007-exokernel-interface.md).
- **Chore:** a scheduled issue of Size S that is not labelled `research`; one small pull request without a spec, plan or log. [Chunk or chore](workflow.md#from-issue-to-chunk).
- **Chunk:** the unit of work, one GitHub issue of Size M or L (or any issue labelled `research`) taken through the seven stages and one pull request. [Chunk or chore](workflow.md#from-issue-to-chunk).
- **Core:** the small trusted program in kernel mode that hands out capabilities; guests run below it. [ADR 0007](adr/0007-exokernel-interface.md).
- **Exokernel:** the kind of core the project builds: it hands out physical memory, processor time, interrupts and device registers as capabilities, and microkernels and library OSes run on it as guests. [ADR 0007](adr/0007-exokernel-interface.md), [ADR 0003](adr/0003-goals-and-minimum-hardware.md).
- **Grill:** stage 2: a cold read of the draft spec, then questions to the maintainer one at a time with recommended answers, until no decision is open. [The grill](workflow.md#the-grill).
- **Guest:** a microkernel, a library OS or a program that runs below the core and asks it for resources by system call. [ADR 0007](adr/0007-exokernel-interface.md).
- **Interposition:** code inside the core that can watch, change or refuse the calls, faults and events crossing between a domain and the core; the word "shim" is retired. [ADR 0009](adr/0009-interposition-placement-and-first-feature.md).
- **Lesson:** guidance from an earlier chunk, one bullet in `docs/lessons/`, read by path when planning and followed by default. [Lessons](lessons/README.md).
- **Stage:** one of the seven steps of the loop: brainstorm, grill, plan, work, review, compound, close out. [The loop](workflow.md#the-loop).
- **Tier:** a build chunk is light (documentation and process changes, with a small diff) or full; the spec header holds which. [Light chunks](workflow.md#light-chunks).
- **Wait:** one of the four points where the loop stops for the maintainer: spec approval, the pause after the plan, the pause before review, and the merge go-ahead. [The loop](workflow.md#the-loop).
