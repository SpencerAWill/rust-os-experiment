# G. Events and faults

Status: Reference: not a decision (2026-12-07). A part of [the exokernel interface note](README.md); the decision is [ADR 0007](../../adr/0007-exokernel-interface.md).

Sources new in part G, read on 2026-12-07 with `pdftotext`: none new as documents. Re-read for events: the seL4 manual 17.0.0 (Chapters 4 to 6, §8.1); Engler et al. 1995 (pp. 7 to 10, 13); Kaashoek et al. 1997 (§5.1, §5.2, §9.1, §9.3); Xen 2003 (§2.1, §3.1 to §3.3); Hand 1999 (§6.3 to §6.5, §7.1); Baumann et al. 2009 (§4.5, §4.6, §5.2, §5.4); Anderson et al. 1992 (Table II). From `reference/text/`: `intel-sdm` 325462-093, `arm-arm` DDI 0487 M.d and `riscv-isa-manual` 20261127, for the counters guests can read. Operations are named, not numbered, as in part F.

## G.1 What reaches a domain

The options are those of *Calls, events and interrupt delivery* in [goals-and-hardware](../goals-and-hardware/4a-multicore-to-interrupts.md#calls-events-and-interrupt-delivery): delivery by A (synchronous calls with protected control transfer), B (events and rings with a notify call) or C (polling); interrupts by a (the core turns them into events), b (direct to the guest, ruled out by [ADR 0004](../../adr/0004-privilege-model.md)) or c (downloaded handlers). What each source delivers:

- **Aegis** delivers four kinds of events: "exceptions, interrupts, protected control transfers, and address translations" (Engler et al. 1995, p. 8). Timer interrupts "denote the beginning and end of time slices" and go to separate start-of-slice and end-of-slice entry points (pp. 7, 8).
- **Xok** gives "explicit notification of the beginning and the end of a time slice" (Kaashoek et al. 1997, §5.1, in B.4), and wakeup predicates, downloaded expressions the kernel evaluates "when an environment is about to be scheduled" (§5.1).
- **Xen** sends notifications "by updating a bitmap of pending event types and, optionally, by calling an event handler specified by the guest OS" (Xen 2003, §2.1). Each guest "can program a pair of alarm timers", and "Timeouts are delivered using Xen's event mechanism" (§3.3.2).
- **seL4**: "Interrupts are delivered as notifications"; the source is not delivered again until the driver calls `seL4_IRQHandler_Ack()`, which "informs the kernel that the userspace driver has finished processing the interrupt and the kernel can send further pending or new interrupts" (manual §8.1). Faults go to an exception handler, "delivered in such a way as to imitate a Call from the faulting thread" (§6.2).
- **Nemesis** sends a memory fault "to the faulting domain" as an event; an event transmission "involves a few sanity checks followed by the increment of a 64-bit value" (Hand 1999, §6.3, §6.4).

**Lean: nine event kinds, in seven rows**, *reasoning* unless cited:

| Kind | Cause | Subject named in the record |
|---|---|---|
| **interrupt** | a source bound to this context (**bind interrupt**, G.4) fired | the interrupt source |
| **timer** | this context's alarm (**set timer**, G.4) expired | none |
| **slice start**, **slice end** | the core began, or took back, this context's slice (B.5, B.6) | the time grant |
| **notify** | another domain's **notify** (H.3) raised a bit in this context's notify word; written when the word goes from zero to non-zero, or when the core's run of attempts at the OR failed, and in both cases only if no earlier notify record is still unread (G.3 item 3, G.6) | none; the bits are in the word, or in a record flagged *unpublished* (G.3 item 3) |
| **fault** | this domain's own fault, if it handles its own (G.5) | **self** |
| **child fault**, **child call** | a fault or an unrecognised call in a domain below, routed here (D.6, G.5) | the receiver's reference to that domain, or to its own child on the path (G.5) |
| **revoked** | a unit of someone's revoke deleted a slot in this table (E.6) | the deleted slot's reference |

A revocation request is a message between guests over a shared frame and a notify (E.2), not a core event, so it has no kind here.

## G.2 Delivery: ring, upcall, polling

The sources combine the three. Xen records the event and then, optionally, calls the guest's handler (§2.1), and the guest may hold the callback off (§3.1, G.3). Aegis dispatches an exception by saving "three scratch registers into an agreed-upon 'save area'", loading the cause, and jumping "to an application-specified program counter value" in user mode, in 18 instructions and 1.5 µs on a DECstation5000/125 (Engler et al. 1995, p. 8). seL4 notifications are polled or waited on: Wait blocks while the word is zero, Poll does not (manual §5.2). Barrelfish polls shared memory, and "a dispatcher awaiting messages on URPC channels will poll those channels for a short period before blocking" (Baumann et al. 2009, §4.6); with sleep and wake-up costing about 6000 cycles, polling for as long as that bounds the overhead at twice it (§5.2).

**Lean: B with polling allowed, and a for interrupts.** *Reasoning:*

1. The core writes every event as a record into the domain's **event queue**, a ring in a frame range the domain names (G.3).
2. The core sets the queue's pending flag. If the context's **upcall mask** is clear, the core then upcalls: it saves the interrupted registers in the queue frame's upcall save area (the register block of F.1; floating-point and vector state stays live, F.1), sets the mask, and enters the domain at its event entry point (G.3). The save area is valid only while the mask stays set, and the interrupted context is resumed by **return from upcall**, one crossing (G.5 item 1). If the mask is set, it does not upcall (G.4). The order of these accesses is G.3's ordering item 4.
3. The domain may read the ring at any time without a crossing, which is polling, and may give up the core until an event arrives with **wait** (G.7).

Interrupts are always taken by the core and become events (option a). Option b would need a guest to own the hardware interrupt, which ADR 0004 forbids. Option c is rejected on the Xok authors' own evidence: "Downloaded interrupt handlers are of questionable utility on exokernels", since their second benefit, "fast upcalls to unscheduled processes", "does not require downloading code, only an upcall mechanism" (Kaashoek et al. 1997, §9.3).

Option A's synchronous transfer is part H's question.
