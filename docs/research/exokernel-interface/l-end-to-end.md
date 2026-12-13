# L. End to end

Status: Reference: not a decision (2026-12-07). A part of [the exokernel interface note](README.md); the decision is [ADR 0007](../../adr/0007-exokernel-interface.md).

The interface walked through the whole system, in five steps. Each names the operations (F.4) and the events (G.1) it uses; a step the interface cannot express is a **finding**, either fixed in the decision or recorded as a limit. *Reasoning* unless cited. *I* is the initial domain; *A* and *B* are two guests.

## L.1 Boot: the initial domain divides authority between two guests

**Before any call.** Role A hands the core a memory map and a hardware description (ADR 0003); the core builds *I* from them as C.4 lists: a memory range for each usable region, a device frame range for each device region, interrupt control, on x86_64 a port range covering all ports, a time grant with budget equal to period on each core, a domain capability to itself, and the boot information frame, which also carries the interface version (F.8) and the counter frequency (G.3).

**Finding 1: the guest images are not in C.4's hand-out.** On x86_64 the boot path is Limine ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md)), whose Module response gives each file's address, size and path, the file arriving as bytes, not loaded as an executable, and whose memory map types modules apart from usable memory ([boot-path](../boot-path/2-bootloaders.md) §2.1). C.4 gives *I* only usable RAM, so *I* would hold no capability to the bytes of the two guests it must start. **Fixed in the decision:** the hand-out also holds a frame range, with **read** and **derive**, for each boot module, listed in the boot information frame. On aarch64 and riscv64 the core is a plain executable started by QEMU (ADR 0005), and how guest images reach memory there (built into the core image, or placed by QEMU) is M2's or M3's.

**Dividing authority** (one batch, F.6, except where noted):

| Action of *I* | Operations |
|---|---|
| Learn the version, if not from the boot information | **interface version**, **probe operation** (F.8), each its own call, since neither is batched (F.6) |
| Receive its children's faults and calls | **set event queue** on **self**, with a frame retyped for the ring (G.3) |
| Make the guests' memory | **retype** frames from a memory range; **derive** (carve) one memory range per guest, from which create domain makes its domain object and table and its page-table pages later come (C.5) |
| Create *A* and *B* | **create domain**, twice, flags zero, each its own call, since create domain is not batched (F.6); each starts stopped, with *I* as parent and handler (D.6) |
| Give each guest its share of the core | **derive** (carve) a time grant from *I*'s, same period, into each table (C.6); *I* keeps a part for itself, since it serves the console below |
| Load each image | **map** a module's frames into *I* (**self**) to read its headers, **derive** the frames into the guest's table, or copy them into new frames and derive those, and **map** them into the guest through the domain capability, naming the slots in the guest's table, where the mappings are recorded (C.1, C.2, D.6 step 3) |
| Start each guest | **write context** (entry point, stack, arguments), **resume** (D.6 step 4) |
| Share a frame and notify rights for M4's message | as H.2's setup: **derive** a frame into both tables, and a domain capability with only **notify**, badged, into each (H.3) |

**Console output**, which M4's demonstrations need for their test to read. Under QEMU the boot console is a UART: devicetree's `/chosen` node has a `stdout-path` property naming the node of the boot console device (`devicetree` 0.4 §3.6, Table 3.7). Measured here (log, 2026-12-07, "console devices measured here", QEMU 11.1.3): on aarch64 `virt` a PL011 at 0x0900_0000, 0x1000 bytes; on riscv64 `virt` an NS16550A at 0x1000_0000, 0x100 bytes, alone in its 4 KiB page; on x86_64 `q35` an ISA serial port at I/O base 0x3F8, interrupt 4. In this interface the first two are device frame ranges and the third a port range (B.1), all in *I*'s hand-out (C.4). Two ways to give a guest output:

- **A device-register grant.** *I* **derive**s the UART's device frame range (or the port range 0x3F8 to 0x3FF) into one guest, which **map**s it with **read** and **write** and writes the transmit register itself; on x86_64 the core opens the ports through the TSS bitmap when the guest runs (B.1). Only one guest can have it: two guests writing one UART's registers would interleave their bytes, and neither can arbitrate.
- **A parent's service** (the lean). *I* keeps the UART and **map**s it into itself (**self**). Each guest gets a console frame shared with *I* and a notify capability to *I* with its own badge, derived from *I*'s capability to itself (C.4, H.3). A guest writes bytes into its frame and calls **notify**; *I* receives a **notify** event, sees the badge, copies the bytes out (F.7's read-once rule, applied by *I*), and writes them to the UART. Both guests print, their output told apart by badge. It needs no core operation beyond those of H2, and it is part J's mediated path (J.1) with the UART as the device.

**Events used:** **notify** (console), **child fault** and **child call** (D.6, in *I*'s ring), **revoked** (a destroyed peer, E.6), **slice start** and **slice end** if a guest asks for them. M4's other demonstrations need no operation: the core takes the CPU back at budget exhaustion (B.6); a guest's crash is a **child fault** to *I*, which calls **destroy** (E.5) while the other guest runs, the other guest's notify capability to the crashed one being revoked, with a **revoked** event (E.5, E.6).

## L.2 A microkernel guest runs its servers and applications as child domains

Guest *A* is a microkernel. Its own tree (D.6):

| Action | Operations | Events |
|---|---|---|
| Create a server and an application from its own memory | **derive** (carve) memory ranges; **create domain** for each; **derive** time grants carved from *A*'s (C.6) | |
| Give the server a device | **derive** a device frame range and an interrupt source into the server's table; the server **map**s the frames and calls **bind interrupt**, then **ack interrupt** after each one (G.4) | **interrupt** |
| Connect application and server | as H.2, with *A* as the common ancestor: **derive** a shared frame and badged notify capabilities into both (C.7) | **notify** |
| Application calls *A*'s kernel | a number in F.8's reserved range traps and becomes a **child call** to *A*; *A* answers with **write context** and **resume** in one **batch**: 2 crossings (D.2) | **child call** |
| Application page fault | routed to *A*; **map**, **write context** if needed, **resume** in one **batch**: 2 crossings (D.2, G.5) | **child fault** |
| *A* schedules threads inside each domain | none: each domain's own scheduler runs in its slice (B.5) | **slice start**, **slice end**, **timer** (**set timer**) |
| A server crashes | *A* receives the fault and **destroy**s or restarts the server; *A*'s other children keep running (D.6, E.5) | **child fault**, **revoked** in the domains that held capabilities derived from the server's or copies of its domain capability (E.5) |

**Limit, not a finding.** A pager that is a sibling of the application cannot be its handler, since handlers are ancestors (D.6); *A* either forwards the fault to the pager at 2 more crossings, or creates the application from the pager so that the pager is an ancestor. Both are expressible. How *A* divides its own time among its children is through the grants it carves; the core's scheduling algorithm across grants is B.5's open item.

## L.3 M4's typed message between two guests

H.2 walks it in full. **Operations:** **retype** and **derive** (the shared frame, into both tables), **derive** (badged **notify** capabilities), **create domain** (in L.1), **set event queue** and **map** (**self**) by each guest, **wait** with a notify target (send and wait in one call), **set timer** (the timeout). **Events:** **notify**, **timer** (a missing reply), **revoked** (the peer destroyed, E.6). 2 crossings per round trip on one core (H.2). Both guests use only what *I* gave them in L.1, which is M4's "using only permissions they were given" ([ADR 0003](../../adr/0003-goals-and-minimum-hardware.md)).

## L.4 The interposition point sees each crossing as an architecture-independent event (#7)

ADR 0004 places the interposition point inside the core at the trap boundary, or as a less privileged component the core forwards events to ([ADR 0004](../../adr/0004-privilege-model.md), decision 5). At the trap boundary:

- **Every call** arrives as F.2's record: the operation number and six argument words, read from saved registers by architecture-specific code, whatever the entry instruction (F.2). Return from upcall and write context also read a register block, and batch a list, from guest memory; each is copied once into core memory (F.7), so the interposition point captures that copy with the call, and sees each batch entry as a call.
- **Every event** is written as a G.3 record at one place in the core (G.8): kind, core index, sequence number, subject, timestamp and payload. A fault's payload has an architecture-independent cause beside the raw syndrome (G.3); an interposition point written once for three architectures works on the first and passes the second through.
- **Per-domain policy** is the interposition settings held in the domain and written by a holder of **control** (J.5 question 2), which is where the interposition-seed note puts its per-domain policies ([interposition-seed](../interposition-seed.md), "Proposed placement"; that note is transcript-derived, so this is a match with a proposal, not evidence).

**Operations used:** at the trap boundary the interposition point observes every operation of F.4 and adds none in version 0; the interposition settings are written through the domain capability with **control** (J.5 question 2); the forwarding variant below uses **create domain** (forward-all flag), **set handler**, **set event queue**, **write context**, **resume** and **batch**. **Events:** all nine kinds of G.1 at the trap boundary; **child call** and **child fault** in the forwarding variant.

**Limit, recorded for #7.** What enters a domain without a crossing is not a crossing, so the interposition point cannot see it: data in shared frames and rings read by polling (H.6), counter reads unless the domain's counter setting withdraws them (J.3), random-number instructions, which cannot be withdrawn at user level on x86_64 or aarch64 (J.5 question 1), cross-core ordering only the core sees (I.2 item 3), and role-B time (J.5 question 9). **The forwarding variant** is expressible for calls and faults: a domain created with the forward-all flag (F.8) under an interposition domain as handler sends every call to it as a **child call**, at 2 crossings (F.8), and its routed faults arrive as **child fault**. Its interrupts, timer and slice events go to its own queue, not to the handler, so a less privileged interposition point sees those only if the core also forwards them, which version 0 does not; that is #7's to decide.

## L.5 A later compatibility domain, or a virtualization-mode guest kind, on the same ABI

**A compatibility domain** ([compatibility](../compatibility.md)), for a Linux system-call personality: a personality domain *P* creates the foreign program's domain *X* with the forward-all flag (F.8). *X*'s SYSCALL on x86_64 puts the number in RAX and arguments in RDI, RSI, RDX, R10, R8 and R9, the same registers as F.1 (`x86-64-psabi` §A.2.1, in F.1), so each foreign call reaches *P* whole as a **child call** record (G.3). *P* does the work with its own operations (**map** into *X* through **control** for memory calls, for one), then **write context** with the result and **resume**, in one **batch**: 2 crossings per foreign call (F.8). Faults reach *P* as **child fault**. Whether the aarch64 and riscv64 Linux conventions also match F.1's registers was not checked (*unverified*); a mismatch costs *P* a register shuffle, not an interface change, since *P* reads the full context. D.3's fork cost (no shared page tables) is the recorded limit for a POSIX personality. A WASI runtime is an ordinary library inside a domain, its calls are procedure calls into the runtime, and it needs no flag (*reasoning*; the [compatibility](../compatibility.md) note's row "implement the WASI calls on our rings" is transcript-derived and gives no source).

**A virtualization-mode guest kind** (ADR 0004's option B, added later with its own ADR): its calls arrive by VMCALL or VMMCALL, `HVC`, or `ecall` from VS-mode (cause 10) ([privilege-model](../privilege-model/7-fit-against-the-goals.md) §7.3), and F.2 makes them the same record, with the number in the same register on x86_64 and aarch64; on riscv64 such a guest's `ecall` is also its SBI call, and how the core tells the two apart is open (F.2). **Finding 2, recorded as a limit:** the rest of such a guest is not expressible in version 0. **Map** has no guest-physical (second-stage) target; G.3's fault causes have no second-stage fault or exit kinds; **read context** and **write context** carry no guest-privileged register state (EL1 system registers, VS-mode CSRs, VMCS fields). ADR 0004 gives these up until B is added ([ADR 0004](../../adr/0004-privilege-model.md), Consequences), and each is additive: a create-domain flag for the guest kind, a map target, new cause values and a larger context block, found by **probe operation** (F.8). The only part that is costly later, how a riscv64 VS-mode guest's core calls are told apart from its SBI calls, is not fixed by version 0: the SBI reserves no EID range for it (F.2), so it is left to the ADR that adds the guest kind, and settling it earlier is cheaper.

**Operations used:** **create domain** (forward-all flag), **set handler**, **set event queue**, **map**, **write context**, **resume**, **batch**, **probe operation**. **Events:** **child call**, **child fault**.

## L.6 Findings

1. **Guest images at boot** (L.1): C.4's hand-out gains a frame range per boot module; fixed in the decision.
2. **A virtualization-mode guest kind** (L.5): only its call path is expressible in version 0; the rest is recorded as a limit, additive later.

Limits recorded, not findings: the sibling pager (L.2, D.6), the inputs an interposition point cannot see without a crossing and the forwarding variant's missing events (L.4, J.5), and fork without shared page tables (L.5, D.3).
