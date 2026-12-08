# H. Messages between domains

Status: Reference: not a decision (2026-12-07). A part of [the exokernel interface note](README.md); the decision is [ADR 0007](../../adr/0007-exokernel-interface.md).

Sources new in part H, read on 2026-12-07: none new as documents. Re-read for messages: the seL4 manual 17.0.0 (§2.2, Chapter 4, Chapter 5, §6.1.6); Engler et al. 1995 (pp. 8 to 10, 13); Kaashoek et al. 1997 (§5.2, §9.1); Xen 2003 (§3.2); Baumann et al. 2009 (§4.1, §4.3, §4.6); Blackham 2012 (§3.1, §3.3, §3.4).

## H.1 The options

H2, the strict stance, says the core multiplexes, protects and notifies, and what a guest can build safely from granted resources stays out of it, including messages over shared frames with a notify event. Its alternatives:

- **H2: shared frames, notify and wait.** The core gives two domains a shared frame (C.7), a **notify** right on each other's domain capability, and **wait** (G.7); the message format, queueing and flow control are the guests'. Xen's I/O rings do this between a guest and a driver domain, with producer and consumer pointers in shared memory; they "decouple the production of requests or responses from the notification of the other party", and a domain can defer notification "by specifying a threshold number of responses" (Xen 2003, §3.2). ExOS pipes are "implemented using Xok's software regions, coupled with a 'directed yield' to the other party when it is required to do work" (Kaashoek et al. 1997, §5.2). Barrelfish's URPC sends cache-line-sized messages through shared memory and the receiver polls (Baumann et al. 2009, §4.6).
- **A message call in the core (seL4, L4).** seL4 endpoints use "a rendezvous model and as such is synchronous and blocking" (manual §4.2). A message is a tag and message registers, the first in CPU registers and the rest in an IPC buffer; the tag's label "is not interpreted by the kernel and is passed unmodified as the first data payload of the message" (§4.1). Capabilities travel in a message if the sender's endpoint capability has Grant, and "The sender retains access to the sent capability" (§4.2.2). Call is "a standard Send operation atomically followed by a variant of Receive which waits for a Reply", and `seL4_ReplyRecv` replies and waits in one call (§2.2). A one-shot reply capability is guaranteed by the kernel never to block (§4.2.4).
- **Threads scheduled by the core** (B.7's alternative 1). seL4 schedules threads "with 256 priority levels" (manual §6.1.6), and an endpoint "maintains a linked list of all threads waiting to send or receive a message" (Blackham 2012, §3.3). This is what lets a message call block one thread without stopping its address space.
- **Protected control transfer** (exokernel), between the two: it "changes the program counter to an agreed-upon value in the callee, donates the current time slice to the callee's processor environment", is atomic, and does not overwrite "any application-visible register", so registers serve "as a temporary message buffer" (Engler et al. 1995, p. 9). It moves control, not a message object.

## H.2 The test case: M4's typed message under H2

ADR 0003 asks that two guests "exchange a typed message using only permissions they were given" ([ADR 0003](../../adr/0003-goals-and-minimum-hardware.md)). Under H2, *reasoning*, counted from the design:

**Setup**, done once by the initial domain *I*: create domains *A* and *B* (D.6), one call each, since create domain is not batched (F.6); then, in one batch (F.6), retype a frame range from its memory and derive it into both tables with **read** and **write** (C.7, the common ancestor); derive a domain capability to *B* with only **notify** and badge 1 into *A*'s table, and one to *A* with badge 2 into *B*'s (H.3); bind nothing else. Each guest then sets its event queue (G.3) and maps the shared frame (**self**, F.3). *A* and *B* hold nothing that names the other's table or memory beyond these.

**The message**, a guest convention in the shared frame: a sequence number, a type tag, a length and the payload. "Typed" is a convention in every option: seL4's label is not interpreted by the kernel either (manual §4.1).

**One round trip**, one core:

1. *A* writes the request into the frame, then calls **wait** with its notify capability to *B* and *B*'s core index as the notify target: one crossing. The core ORs that capability's badge, 1, into *B*'s notify word, writes a notify record into *B*'s ring, makes *B* runnable if it is waiting and not stopped (G.7), and *A* gives up the core until an event arrives for it.
2. The core runs *B* (if *B*'s grant has budget left, G.7), resuming its earlier wait or upcalling it. *B* takes its events by G1 to G3 (G.3 item 4), so it reads the notify record and stores its consumer index before it swaps its notify word to zero with acquire and release ordering, as G3's order and the gate require; it sees badge 1, and so also sees what *A* wrote before its call (G.3, ordering item 3), and **copies the message into its own memory before checking it**: *A* can still write the frame, so *B* applies F.7's read-once rule itself. It checks the type tag and the length against what it expects, acts, and writes the reply.
3. *B* calls **wait** with its notify capability to *A* (badge 2) and *A*'s core index: one crossing. *A* runs and reads the reply.

That is **2 crossings** per round trip, or **4** if notify and wait are separate calls. Nothing in it is a core message: the core moved a badge bit and a context switch.

**Failure.** If *B* never answers, *A*'s wait does not return; *A* arms **set timer** (G.4) before waiting, and the timer record ends the wait. This meets the *Failure and restart* point that "call paths need a timeout or error return from the first version" ([goals-and-hardware](../goals-and-hardware/4c-failure-to-conflicts.md#failure-and-restart)). If *B* is destroyed, *A*'s notify capability to it, a copy of *B*'s domain capability, is deleted by the destruction's revoke of *B*'s original, and *A* gets a revoked record (E.5, E.6).

## H.3 Notify

**Notify** (*reasoning*, the lean): needs a domain capability with the **notify** right, and a core index (the context to notify; M4 has one core); it fails with *no grant on that core* if the target domain has no context on that core (F.4). The capability carries a **badge**, one word set by whoever derived it (in derive's first range word, which carries the badge when the source is a domain capability, F.4), as seL4's badge is "a data word chosen by the invoker of the mint operation" (manual §4.2.1). A capability no derive has badged, such as the one create domain returns (D.6) or the initial domain's capability to itself (C.4), has badge 0, and notify through a capability whose badge is 0 fails with *invalid argument*, as does wait with such a notify target (*reasoning*, the lean): a badge-0 notify would OR nothing in, so a record written for it would not mark the word's change from zero to non-zero (G.1), and refusing it at notify covers those capabilities too, which a check at derive would not. The core ORs the badge into the target context's notify word, as seL4's Signal "updates the notification word by bit-wise or-ing it with the badge" (§5.2); writes a notify record only if the word was zero and no earlier notify record is still unread (G.3 item 3, G.6); and makes the context runnable if it was waiting and is not stopped (G.7). It returns at once. If its attempts at the OR all fail, the badge goes into the core's unpublished bits and, unless an earlier notify record is still unread, into a new record flagged *unpublished*, which takes the held bits out of the core (G.3 item 3). **Wait** takes the same two arguments for its optional notify target (G.7). A sender cannot choose its badge, and a capability derived from a badged one keeps the badge, as seL4's badged capabilities "cannot be unbadged, rebadged" (§4.2.1, §5.1); so a receiver tells senders apart by the deriver's choice; a sender in a loop sets bits already set and adds no records.

It is bounded work with no queue: at most *N* attempts at the OR, then the fallback to the core's unpublished bits (G.3 item 3), since on x86_64, and on aarch64 without FEAT_LSE, an OR that returns the old value is a loop that stores to the word can defeat, and on aarch64 without FEAT_LSE other accesses near the word and the monitor's own clearing can too (G.3 item 3); the target's own context is the only thing that waits on its word. seL4 notifications can have several threads waiting (manual §5.2), which needs a queue; under H3 there is one context per core (B.7), so none is needed.

Notify carries no data (A.1). The badge is not a payload: the sender cannot change it.

## H.4 The measures

A crossing is an entry into the core and its return (B.7). Counts are from the designs (*reasoning*); figures are cited with their machine.

| Measure | H2: shared frame, notify, wait | Message call in the core | Threads scheduled by the core |
|---|---|---|---|
| Crossings per M4 round trip, one core | 2 (notify combined with wait), 4 if separate | 2: Call, then the server's ReplyRecv (manual §2.2) | 2 with an endpoint as in the middle column; the threads add no crossing and save none |
| Crossings per round trip, sender and receiver on two cores | 0 if both poll (Barrelfish's URPC, Baumann et al. 2009, §4.6); 2 plus an interrupt between cores to wake a waiting receiver (part I) | 2, plus an interrupt between cores (part I) | as the middle column |
| Latency figures | DEC5000, 1995: ExOS shared-memory ping-pong with Aegis's directed yield, 5.7 µs each way (Engler et al. 1995, Table 8, p. 10); 2×2-core AMD Opteron 2220, 2.8 GHz (Baumann et al. 2009, §4.1): URPC between cores, 450 cycles (Table 3) | DEC5000, 1995: ExOS LRPC over protected control transfer, 6.3 µs round trip (Table 8, p. 10); same AMD: L4 IPC, 424 cycles, L4Ka::Pistachio of 2009-02-25 (Table 3, footnote 3) | same AMD: Barrelfish's own one-way LRPC, through a scheduler activation and its user-level thread scheduler, 757 cycles (§4.3, Table 1) |
| Core object types added | none: notify is a right on the domain capability, the queue is the guest's frame | endpoint, reply object; message registers and an IPC buffer (manual §4.1, §4.2.4) | thread (TCB) and, with MCS, scheduling context (B.7) |
| Core operations added | set event queue, notify, wait, set timer, bind interrupt, ack interrupt; all needed for events anyway (part G) | send, receive, call, reply-receive, capability transfer in a message (§4.2.2), plus part G's | thread create, configure, suspend, resume, priority, plus the middle column's |
| Fit with F.5 and H3 | yes: no call blocks; wait gives up the core for the whole domain, as it asked | no: a rendezvous call blocks, and under H3 it would stop the domain's only context on that core (B.7) | yes, by making threads core objects, which reverses H3 |
| Verification (goals-and-hardware §5) | every operation does fixed work; no queue of waiters | an endpoint's queue of waiting threads is unbounded, so its deletion needs a preemption point (Blackham 2012, §3.3), and so does badge removal (§3.4) | as the middle column, plus a scheduler over any number of threads; seL4 had to remove lazy scheduling because dequeuing blocked threads was unbounded and "it is not feasible or even meaningful to add a preemption point" there (§3.1) |

**What the figures show.** On the DEC5000 a round trip by shared memory and directed yield was two one-way trips of 5.7 µs, about 11.4 µs, against 6.3 µs by protected control transfer (Engler et al. 1995, Table 8). Both ran over Aegis's directed yield or transfer, which donates "the remainder of a process' current time slice to another (specific) process" (p. 13); protected control transfers "are treated as a special case for efficiency" on their own system call path (p. 8), 30 instructions (p. 9). *Reasoning:* the gap is the fast path into the callee, not the message copy, and H2's combined notify-and-wait can take such a path in M3. On the Opteron, URPC between cores was within 7% of L4's in-core IPC, and "inter-core messages are cheaper than intra-core context switches in direct cost" (Baumann et al. 2009, §4.6). None of these is this project's machine; M4 measures its own.

**Latency open item.** Under H2 the receiver runs on its own time grant, so a reply waits if *B* has used its budget for the period. seL4's MCS lends the caller's scheduling context to a passive server (manual §6.1.11, in C.6) and the exokernel's transfer donates the slice (Engler et al. 1995, p. 9). Directed yield and time donation are deferred (H.5). *Reasoning:* M4 needs only that the message arrives, not a bound on when.

## H.5 What the core admits, and why guests cannot provide it

For each abstraction the core keeps under H2, why a guest cannot provide it safely, *reasoning* from the cited sources:

| Abstraction | Why a guest cannot provide it safely |
|---|---|
| **Event delivery** (the record, the upcall, the mask) | Only the core takes traps and interrupts: a guest runs with interrupts unmasked and cannot mask them ([ADR 0004](../../adr/0004-privilege-model.md)), and entering a domain at its entry point is a privileged switch of address space. A guest could poll for its own state, but not learn of a fault or a slice end it did not cause. |
| **Notify and wait** | On one core, a domain that is not running cannot read shared memory; only the core can make it run. Xok's authors note that fast "upcalls to unscheduled processes" need "only an upcall mechanism" (Kaashoek et al. 1997, §9.3), but the mechanism must be the core's. Barrelfish's dispatchers poll, then block and ask their monitor "to be notified when messages arrive" (Baumann et al. 2009, §4.6); here no guest can wake another without the core. |
| **One alarm per context** | The core keeps the hardware timer (C.4). A guest timer service could serve other guests through notify, but would itself need a wake-up at a time it chooses. Xen gives each guest alarms and leaves the timer queues to guests (Xen 2003, §3.3.2); one alarm per context is the same split. |
| **Bind and ack interrupt** | The interrupt controller is shared by all sources; masking one is a controller register write that the core holds (C.4). Mapping the controller into a guest would let it mask or steal every source. |

**Not admitted** (*reasoning*):

- **A message call, endpoints and message copying.** The shared frame carries the data, and a guest copies it once (H.2). The call would block against F.5 and H3, and add unbounded queues (H.4).
- **Capability transfer in a message.** Derive with a destination table and the insert window does it without a message (C.7, F.3).
- **Threads and priorities.** H3 (B.7).
- **Directed yield and time donation.** A guest cannot provide them, since only the core switches domains and accounts time (C.6). Xok's authors found "time slices, initiation/termination upcalls, and directed yields" valuable, including for "two applications communicating through a shared message queue" to "yield to each other" (Kaashoek et al. 1997, §9.1). They are deferred, not rejected: M4 does not need them, and adding an optional target to wait later breaks no guest (criterion 3).

## H.6 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** helps; a microkernel guest builds its own IPC (synchronous, asynchronous, typed or not) over frames and notify, and two different guests can use two different protocols. A guest that wants seL4-style IPC implements it in its own domain tree.
- **S2, record and replay:** helps; the only core inputs are notify records and wake-ups. Data written to a shared frame by another domain is an input the recorder must capture as memory, which a message call would have shown at the trap boundary instead.
- **S3, fast server:** neutral to helps; hinders by the delay of a reply from a receiver that has used its budget (H.4); 2 crossings per round trip on one core as with a message call, 0 across cores by polling, and Xen-style rings batch many requests per notify (§3.2). The cost is the latency open item (H.4).
- **S4, untrusted tenants:** helps; a tenant reaches another only through a frame and a notify right it was given; a notify flood leaves at most one record unread in the receiver's ring, and none more until the receiver has read it, whether or not the core's runs of attempts at the OR fail (G.3 item 3); the receiver validates a copy. The risk is a receiver that reads the shared frame twice, which is the guest's bug, not the core's.
- **Role 2:** fixed work per operation and no queues serve verification; across cores, wake-ups need part I's interrupts.
- **Trusted roles A to D:** no effect.

## H.7 Verdict

The evidence supports **H2** for messages: the core holds event delivery, notify, wait, one alarm per context and interrupt binding, and no message call, endpoint or core-scheduled thread.

- *Criterion 1:* none of the three options rules out a role-2 goal, a scenario or an M4 demonstration; seL4-style IPC remains buildable by a guest (H.6).
- *Criterion 2:* M4's typed message needs only C.7's shared frame and H.3's notify and wait (H.2), all of which part G needs anyway.
- *Criterion 3:* adding a message call or time donation later breaks no guest; removing one would. The lean is the reversible side.
- *Criterion 4:* 2 crossings per round trip, as seL4's Call and ReplyRecv, if notify is combined with wait; 0 across cores by polling. The measured gap between shared memory with yield and a protected control transfer on Aegis (H.4) is a fast-path question for M3, not a reason for a message object.
- *Criterion 5:* no new object type; every operation does fixed work with no queue of waiters, whereas endpoints needed preemption points in seL4 (Blackham 2012, §3.3, §3.4).
- *Criterion 6:* *share a frame, notify, wait* is three steps a learner can follow.

**Recorded costs:** a receiver that has used its budget delays the reply until its next period (H.4); every guest must copy before validating (H.2). Both are M4's to measure.

## H.8 Part H in one sentence each

- **Message:** two domains exchange a typed message by writing it into a frame they both hold and calling wait with a notify target, 2 crossings per round trip, the receiver copying the message before checking its type and length.
- **Notify:** ORs the non-zero badge its deriver chose (badge 0 is refused) into the target context's notify word in at most *N* attempts, holding it in the core if they fail, writes a record, flagged *unpublished* when it carries held bits, only when the word goes from zero to non-zero or a run fails, and only if no earlier notify record is unread, so at most one is, and makes the target runnable if it is waiting and not stopped, with no queue.
- **Admitted:** event delivery, notify and wait, one alarm per context, and interrupt binding are in the core because no guest can wake, interrupt or enter another domain; message calls, endpoints, core threads and time donation are not.
