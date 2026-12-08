# D. Domain structure

Status: Reference: not a decision (2026-12-07). A part of [the exokernel interface note](README.md); the decision is [ADR 0007](../../adr/0007-exokernel-interface.md).

## D.1 The options

- **H1, the domain tree.** A domain creates child domains from a subset of its capabilities through the same interface; each domain's faults and the calls the core does not recognise go to a handler, its parent by default. M4 needs one level; deeper nesting is designed for.
- **Flat.** One domain per guest, created from the boot authority; a guest cannot create domains, so it isolates its applications by other means (the compiler, which [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md) allows) or not at all.
- **Freely named handlers.** Domains are created without a hierarchy, and each names any handler it holds a capability to, as seL4 threads name an exception endpoint; with no handler, a faulting seL4 thread is paused and "will not run again" (manual §6.1.13, §6.1.13.1). An unknown system call is delivered with the caller's registers "so that it may, for example, emulate the system call if a thread is being virtualised" (§6.2.2).
- **Fluke, recursive virtual machines.** A parent nests children whose entire state is "logically a subset of the state of the parent process" (Fluke §3.1); the kernel's low-level calls are never interposed on, since a parent need "merely ... retain control over the resources to which the system calls refer" (§4.2); a child's page faults go to the parent "as an IPC message" (§4.2.1); higher-level services are IPC protocols each layer may interpose on (§4.3); the parent can read and set the state of every kernel object of a child (§4.2.2, §4.2.3).

L4Linux shows the same structure as H1 for one guest: each Linux process is an L4 task whose pager is the Linux server, and L4 "converts any Linux user-process page fault into an RPC to the Linux server" (L4Linux §4.2); system calls are IPCs to the server, either from a modified C library or from a "trampoline" exception handler that catches the native trap instruction for binary compatibility (§4.2).

## D.2 The measures

A *crossing* is one entry into the core and its return (B.7). Counts are from the designs (*reasoning*) unless a figure is cited.

| Measure | H1, domain tree | Flat | Freely named handlers | Fluke |
|---|---|---|---|---|
| An application's call to its guest kernel, round trip | 2: the call, routed to the handler as an event; the handler's call that resumes the application with the result | 0, a procedure call within the guest's domain, with no hardware isolation; the application cannot be a separate domain | 2, as H1 | 2 per IPC round trip; each layer that interposes on the protocol adds a round trip (§4.3) |
| A page fault fixed by the guest kernel | 2 if the map and the resume are one batched call (part F), 3 otherwise | not applicable to an application inside the guest; a fault of the guest itself goes to the initial domain or destroys it | as H1 | 3: the fault IPC to the parent, its remap, its reply (§4.2.1) |
| A core call by an application | 1 | 1 | 1 | 1, whatever the depth (§4.2) |
| Figures with machine and date | none of this project's; L4Linux has the structure (below) | none | seL4's are not cited here | below |
| Part L's guests (B.7) | all: a microkernel guest's servers and applications are child domains, and a compatibility domain's calls go to its handler | a microkernel guest cannot isolate its servers in hardware, so part L step 2 cannot be expressed | all, if guests may create domains, which gives H1 without the default | all but binary compatibility, which the paper does not describe |
| Core object types and operations added beyond H3's domain | none; in the domain, a parent link and a handler; operations create, destroy, set handler, read and write context, resume | none; create and destroy, for the initial domain only | as H1, with a handler that may be any domain | several types, each with create, destroy, move, reference, get-state and set-state, plus type-specific operations (§4.2, Figure 7) |
| Destroying or revoking a subtree | one stepped revoke of the memory range the child was built from (C.5) | per domain; no subtree | the same as H1, since lifetime follows the supplied memory (C.5) whatever the handler; a handler that is destroyed leaves its domains without one | the parent destroys the subtree (§3.1.1); cost not reported |

**Figures.**

- *L4Linux, 133 MHz Pentium, L4 version 2, Linux 2.0.21* (L4Linux §5.1; SOSP 1997): `getpid` took 223 cycles on native Linux, 526 on L4Linux and 753 through the trampoline; entering and leaving kernel mode cost 82 cycles natively, against "two IPCs taking 356 cycles in total" on L4Linux (§5.2, Table 2, Figure 5). Recompiling Linux was 6–7% slower than native, and the AIM benchmark averaged 8.3% slower (§5.3); "Typical penalties range from 5% to 10%" (§5.4). Running the server in a small address space, so that crossings flush no TLB, "improves IPC performance by at least a factor of 2" (§4.2).
- *Fluke, 200 MHz Pentium Pro, 128 MB* (Fluke §6; OSDI 1996): a null system call took 2.0 µs, a context switch 7.5 µs and a null cross-domain RPC 14.9 µs (Table 3). Nesting layers cost "typically 0--35%, but only on certain classes of applications" (abstract): a tracing layer that interposes on file reads cost 34% on a file-read test, and a layer that remaps memory through itself cost 1–4% per level in the kernel (§6.3).

**What reduces the two crossings.** *Reasoning*, with the sources that show each:

- One call for the handler's reply and its mapping work (batching, part F), so a fault costs 2, not 3.
- Address-space tags, so a crossing flushes no TLB: L4Linux's factor of 2 above came from avoiding flushes on a Pentium (§4.2); whether each architecture's tags (PCID, ASID) serve here is part I's question.
- A shared queue the guest kernel polls on another core, which needs no crossing (Barrelfish, B.7).
- Work the application's own library can do, as a library OS would, which needs no crossing at all. L4Linux sent even `getpid` to the server to keep Linux changes small (§4.2).

## D.3 Weighed with H3, and B.7's limits

H3 (supported in B.7) gives a domain one context per core and no core-scheduled threads, so under H1 a guest's applications are its child domains and every isolated application costs a domain object, a table and page tables, all from memory the guest supplies (C.5). The two fit (*reasoning*): H3 leaves a single place, the domain, for the parent link and the handler, and C.5's caller-supplied memory already gives H1's subtree lifetime, which Fluke names "hierarchical resource management" (§3.1.1). So H1 adds to the core a parent link, a handler and the routing in D.6, not a new object type.

B.7 recorded two limits; under H1:

- **A thread that blocks on something the core does.** While a child's fault or unrecognised call waits for its handler, the child's context on that core is stopped, and the child's other threads cannot run there. *Reasoning:* the handler can save the child's registers with read context, then write context with the program counter at the child's event entry point and registers in a convention the two guests agree (one saying "this thread is blocked", say), and resume it, so the child's own scheduler runs another thread, as scheduler activations' "blocked" upcall does (Anderson et al. 1992, Table II, in B.7). That is handler policy and needs no core operation beyond read context, write context and resume; the core writes no record for it, since G.1 has no such kind and only the core writes records (G.3 item 2). The exokernel's alternative, delivering hardware exceptions to the application itself (Engler et al. 1995, p. 8), would let a child see its own faults first; that is a delivery question, left to part G.
- **Fork without shared page tables.** Under H1 and H3 a POSIX domain's fork creates a child domain and maps each frame into it, copy-on-write faults coming back to the parent as events; batched maps (part F) cut the calls, but ExOS's 6 ms fork against under 1 ms on OpenBSD, "because Xok does not yet allow environments to share page tables" (Kaashoek et al. 1997, §6.1, in B.7), is the expected order of cost. Sharing page-table pages between domains would be a later operation; M4 does not fork. Recorded as a limit for a POSIX compatibility domain.

## D.4 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** H1 helps: a microkernel guest isolates its servers in hardware and handles their faults, and a crashing guest's subtree goes with it. Flat hinders: a microkernel guest cannot be one in the sense S1 means. Freely named handlers and Fluke help as H1.
- **S2, record and replay:** neutral across all four; each fault and routed call is a core crossing, so a recorder at the core sees it.
- **S3, fast server:** H1, free handlers and Fluke cost 2 crossings per call from an isolated application to its guest kernel (L4Linux: 2.4 times native `getpid`, 5–10% on whole workloads, §5.2, §5.4); flat costs none but isolates nothing. A server on S3's path can run as one domain, so the cost falls only on applications that are isolated.
- **S4, untrusted tenants:** H1 and Fluke help: a parent controls everything its children reach (Fluke's "border control", §3.2), and a child cannot change its own handler unless it holds its own domain capability with the control right. Fluke's authors note that Mach "allows a task to change its own exception port reference, potentially allowing a buggy or uncooperative task to escape the debugger's control" (§5.3); freely named handlers carry the same risk unless the right to set the handler is withheld.
- **Role 2:** no option rules out production use, hostile guests or multicore; routing is per domain and needs no shared state beyond the parent link (part I).
- **Trusted roles A to D:** no effect. Above the core, every domain trusts its ancestors, the initial domain at the top (C.4).

## D.5 Verdict

The evidence supports **H1**, with two refinements taken from the alternatives: the handler may be any ancestor, set by whoever holds the domain's capability with the control right (seL4's freedom, limited to the tree), and a domain cannot set its own handler unless given that capability (Fluke §5.3).

- *Criterion 1:* no option rules out a role-2 goal, a scenario or an M4 demonstration. Flat hinders S1 and cannot express part L step 2, but ADR 0003 lets a guest isolate its programs with the compiler, so it rules nothing out.
- *Criterion 2:* M4 needs one level, which H1 and flat both give.
- *Criterion 3:* adding a hierarchy later would change domain creation for every guest, while removing H1's ancestor restriction on handlers later breaks no guest (*reasoning*).
- *Criterion 4:* H1 has the same crossings as freely named handlers and Fluke; flat's 0 buys no isolation. The two-crossing cost stands (L4Linux, above) and is reduced by batching and address-space tags.
- *Criterion 5:* H1 adds no object type to H3's domain. Fluke adds several types with state export for each; its full state visibility serves checkpointing and migration (§3.1.2), which M3 and M4 do not need.
- *Criterion 6:* "a guest's applications are its children" is one rule a learner can follow.

## D.6 Under H1: creating a child, routing, and the fallback

**Creating a child.** *Reasoning*, with the operations named but not numbered (part F gives the convention):

1. **Create domain:** names one memory range, in which the domain object and its table are made and from which its page-table pages later come, and the table's size (C.5). It returns a domain capability with every right in the caller's table. The new domain's parent is the caller, its handler is the caller, and it is stopped.
2. **Derive** into the child's table through that capability (C.7): frames, time grants carved from the parent's (C.6), interrupt sources, and anything else the child should hold. The child starts with nothing else: not its own domain capability, unless the parent gives it, so it cannot change its own handler. Everything it holds is derived from the parent's capabilities, so it is a subset by construction.
3. **Map** frames into the child's address space through the domain capability, naming the frame capabilities step 2 put in the child's table, since a mapping is recorded in the table of the domain it is in (C.1), as Fluke's parent remaps memory into a child (§4.2.1) and L4Linux's server maps pages into a process (§4.2).
4. **Write the context** (entry point, stack, argument registers) and **start** it, as seL4's thread-register calls do (manual §6.1.14).

A flag given at creation makes every call of the child go to its handler, for a compatibility domain whose own call numbers would collide with the core's (*reasoning*: under ADR 0004 call numbers do not depend on the entry instruction, so a foreign system call can look like a core call); part F fixes the flag and part L step 5 tests it.

**Routing.** A fault, or a call the core does not recognise, in domain *D* becomes an event carrying *D*'s registers and the cause (part G fixes the record; seL4 §6.2.2 and §6.2.7 carry the same contents). It goes to *D*'s handler if that domain accepts child events (it has an event queue set up to receive them, and is not being destroyed, E.5); otherwise to the nearest ancestor above the handler that does. A record routed to a handler whose destruction begins just after is lost with that handler's queue, and *D*'s context stays stopped. When *D* was created from memory that came down through the handler's table, as it does when the handler or a domain below it created *D*, the destruction destroys *D* too, since it revokes every memory range in the dying domain's table (C.5, E.5); otherwise an ancestor finds *D* among its stopped children when it rereads its state (G.6) (*reasoning*). *D*'s context on that core stays stopped until the receiver resumes it (with registers changed, if it chooses), or destroys it. The walk is bounded by a maximum nesting depth fixed in the core (*reasoning*: it keeps the routing work bounded, goals-and-hardware §5; M4 needs depth 1, and the value is M3's). Limiting handlers to ancestors also rules out cycles. A pager that is a sibling is reached through the parent, at 2 more crossings, until the restriction is lifted.

**Fallback.** If no ancestor up to the top accepts the event, or *D* has no handler, *D* is destroyed in E.5's units: its contexts are stopped; every copy of *D*'s domain capability, in any table, is revoked, its holder told (E.6); each memory range in its table is revoked, which destroys its child domains and the objects made from it, and then deleted; every other capability in its table is deleted (C.3, so what it passed on survives under its parent's capabilities) and with it every mapping, queue binding and interrupt binding of *D*, all recorded in *D*'s own slots (C.1); its time grants, each revoked and then deleted, go last; and its table, domain object and page-table pages return to the memory range it was created from (C.5); all in bounded, restartable steps charged to *D*'s own remaining grants, except the frees after its last grant goes, which wait for a call by its creator or an ancestor, who learns of the wait by inspect (*reasoning*; part E bounds the steps, E.5 "Who pays"). This combines *Failure and restart* option B, delivery to a handler (seL4 manual §6.2), with option A as the fallback, as Nemesis kills a domain that misses its revocation deadline and reclaims its frames (Hand 1999, §6.2), both in [goals-and-hardware](../goals-and-hardware/4c-failure-to-conflicts.md#failure-and-restart); seL4 instead pauses a thread with no handler for good (manual §6.1.13.1). The initial domain has no ancestor, so a fault in it destroys everything above the core; it is trusted for that reason (C.4).

**Part D in one sentence** (routing and the memory return are spike property P5): a fault or unrecognised call in a domain goes to its handler, or, if the handler does not accept child events, to the nearest ancestor above it that does, within the depth limit; a handler being destroyed does not accept; if none does, the domain is destroyed, every copy of its domain capability revoked, its memory ranges and time grants revoked and its other capabilities deleted, and its memory returned to the one range it was created from.
