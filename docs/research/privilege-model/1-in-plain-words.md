# Privilege model: 1. In plain words

Status: Reference: not a decision (2026-12-06); the decision is [ADR 0004](../../adr/0004-privilege-model.md). A part of [the privilege model note](README.md).

## 1. In plain words

A processor runs code at different levels of privilege. Code at the top level can change anything: which memory each program sees, which device it may touch, when a timer interrupts it. Code lower down can only do what the level above allows, and when it tries something it is not allowed, the processor stops it and hands control upward.

This project calls the one piece of code it fully trusts the **core** (the exokernel). Everything else, the microkernels and library operating systems built on top of it, are **guests**. The core's job is to hand out the machine (memory, processor time, devices) to the guests and to take it back, while the guests decide how to use what they were given. The question of this note is which privilege level the core sits at, and which one the guests get.

An analogy: the core is the manager of a building, the guests are tenants.

- **Option A, tenants in rooms.** The manager lives on the privileged level ("kernel mode"); each tenant lives in an ordinary room ("user mode"). A tenant cannot fit a lock or move a wall; for every key (every page of memory mapped into its address space) it asks the manager, who checks the request and fits the key. This is how a classic operating system treats its programs; the original exokernel ran its library operating systems this way too, and on x86 they changed page tables by system call ([goals-and-hardware §2](../goals-and-hardware/2-prior-work.md#2-prior-work), Xok 1997 §5.1).
- **Option B, tenants with flats.** The manager moves up one more level, to a floor that processors added for running virtual machines ("virtualization mode"). Each tenant now gets a whole flat with its own front door: inside it, the tenant runs its own kernel mode, sets its own internal locks (its own page tables) and handles most of its own problems without calling the manager. The manager still owns the outer walls: a second layer of address translation, which the manager alone controls, decides which real memory each flat contains, and certain actions (touching a device, an outside interrupt, a timer the manager set) still bring the manager in. A trip to the manager is called an *exit*.
- **Option C, variants of B.** On aarch64 the manager can run as an ordinary kernel on the virtualization floor (VHE); and on any architecture the whole building may itself sit inside someone else's virtual machine, so the core is a guest of another hypervisor.

In both A and B some code is still above the core: firmware that ran before it and firmware that stays resident (the "trusted roles" of [goals-and-hardware §1](../goals-and-hardware/1-goals-and-trust.md#1-goals-and-trust)). Neither option removes that; they differ in which firmware calls the core can see and stop.

Sections 2 to 4 take each architecture in turn: what a guest can do by itself under each option, what it must ask the core for, what the core must save when it switches between guests, which firmware calls the core can intercept, and what QEMU on the development Mac shows.
