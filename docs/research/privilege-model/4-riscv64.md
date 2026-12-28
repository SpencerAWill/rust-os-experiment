# Privilege model: 4. riscv64

Status: Reference: not a decision (2026-12-06); the decision is [ADR 0004](../../adr/0004-privilege-model.md). A part of [the privilege model note](README.md).

## 4. riscv64

RISC-V has three base privilege modes, U (programs), S (the operating system) and M (firmware, the most privileged), and the H extension splits S into HS, where a hypervisor runs, and two virtualized modes VS and VU for a guest's kernel and programs (`riscv-isa-manual` 20261127 Vol. II §5.1, Table 120). The firmware in M-mode stays resident and is called through a defined interface, the SBI (`riscv-sbi` 3.0, Chapter 1), as Arm's EL3 firmware is through `SMC` and PSCI (§3, `arm-smccc` §2.1). Both options run on the development Mac under TCG with OpenSBI as the M-mode firmware; there is no RISC-V accelerator here. Interrupt-controller claims cite `riscv-aia` 1.0 (revised 20250312).

### Option A

*Core in S-mode, guests in U-mode.*

**What a U-mode guest can do by itself.** Unprivileged instructions on memory the core mapped. A CSR's address bits [9:8] give the lowest privilege that may access it, and an access from below raises an illegal-instruction exception (`riscv-isa-manual` Vol. II §2.1), so a guest cannot write `satp`, the page-table base (§4.1.11), or `stvec`.

**What it must ask the core for.**

- *Memory and faults.* Every mapping is the core's. Measured here: the guest's load from an unmapped address trapped to the core with `scause=0xd` (load page fault) and `stval=0x80600000` ([this note's log](../../chunks/009-privilege-model/log.toml) 2026-12-06, "riscv64-a-opensbi").
- *Calling the core.* `ecall` from U-mode; measured here as `scause=0x8` (same entry). It reaches S-mode, not firmware, because M-mode delegated it: all traps go to M-mode unless `medeleg` delegates them (§3.1.8), and OpenSBI's `medeleg` value printed at boot, 0x0000000000f4b509, has bit 8 set ([this note's log](../../chunks/009-privilege-model/log.toml) 2026-12-06, "realised machine"; that the bit is 8 is *reasoning* from the value).

**Preemption.** Interrupts "for higher-privilege modes, y>x, are always globally enabled regardless of the setting of the global yIE bit" (`riscv-isa-manual` Vol. II §3.1.6.1), so a U-mode guest cannot mask the core's S-mode timer, and the core needs to clear no mask bit on entry, unlike `RFLAGS.IF` on x86_64 and `PSTATE.I` on aarch64 (§2, §3; *reasoning* from the quoted rule). Measured here: the supervisor timer interrupt (`scause=0x8000000000000005`) was taken from the guest ("riscv64-a-opensbi"). The core armed it through the SBI timer call (`riscv-sbi` §6.1); with Sstc, S-mode can arm `stimecmp` itself (§4.1.12), and OpenSBI reported `sstc` ("realised machine"). Which of the two OpenSBI used underneath was not examined: *unverified*.

**What the core saves.** *Reasoning,* from the registers above: x1 to x31, `sepc` and the `sstatus` bits for the return, the guest's `satp` (which carries an ASID, §4.1.11), and the floating-point and vector state. No hardware structure holds a guest.

**Multicore.** *Reasoning:* as on aarch64 A, a guest may run on any hart. `SFENCE.VMA` "orders only the local hart's implicit references" (§4.2.1), so the core must interrupt other harts to invalidate their TLBs; through SBI that is the RFENCE extension (`riscv-sbi` Chapter 8).

**Firmware calls the core can intercept (*authority at boot*).** A guest's `ecall` reaches the core (above), so a guest can call firmware only through it. Above the core, M-mode keeps real authority: it chooses what to delegate (§3.1.8; "Traps never transition from a more-privileged mode to a less-privileged mode", same section), can trap the core's `satp` writes, `SFENCE.VMA`, `WFI` and `SRET` through `mstatus.TVM`, `TW` and `TSR` (§3.1.6.6), and its physical memory protection (PMP, §3.7) limits what memory the core reaches. The core's own SBI calls (timer, IPIs, remote fences, starting harts with HSM, Chapter 9) are calls into that firmware.

**Second-stage translation, delivered interrupts and exits.** None are used: they are H-extension features (§5.2), and A runs with H absent. On QEMU 11.1.3 that took `-cpu rv64,h=false`, because the default `rv64` CPU has H, and with it the core started in HS-mode and the core-mode check failed ([this note's log](../../chunks/009-privilege-model/log.toml) 2026-12-06, surprise "`-M virt -bios default` with no `-cpu`").

### Option B

*Core in HS-mode, guest kernels in VS-mode with their programs in VU-mode, behind G-stage tables.*

**What a guest kernel can do by itself.** When V is 1, the VS CSRs stand in for the S CSRs, so a guest kernel's ordinary supervisor instructions work on its own copies (`riscv-isa-manual` Vol. II §5.2).

- *Page tables.* The guest's `vsatp` gives the VS-stage translation, and `hgatp`, owned by HS-mode, gives the G-stage from guest-physical to physical (§5.5, §5.2.18, §5.2.10). Its `satp` writes and `SFENCE.VMA` raise a virtual-instruction exception only if the core sets `hstatus.VTVM` (§5.2.1, §5.6.1).
- *Exceptions and system calls.* The core can hand chosen exceptions to the guest through `hedeleg`, and interrupts through `hideleg` (§5.2.2); ecall from VU (bit 8) and page faults (12, 13, 15) are delegable there (Table 121). *Reasoning:* with those delegated, the guest's programs call the guest kernel without the core.
- *Timer.* With Sstc the guest has its own `vstimecmp`, compared against the time plus `htimedelta` (§5.2.19, §5.2.7).

**What it must ask the core for.**

- *Memory.* A guest-physical address the G-stage does not map is a guest-page fault to HS-mode, with the address shifted right by 2 in `htval` (§5.5.2, §5.2.8). Measured here: `scause=0x15` (21, load guest-page fault), `stval=0x80600000`, `htval=0x20180000`, which shifted left by 2 is 0x80600000 ([this note's log](../../chunks/009-privilege-model/log.toml) 2026-12-06, "riscv64-b-opensbi"). Guest-page faults (20, 21, 23) and virtual-instruction exceptions (22) cannot be delegated to VS (read-only 0 in `hedeleg`, §5.2.2, Table 121).
- *Calling the core, and firmware.* `ecall` from VS-mode has its own cause, 10, "so they can be delegated separately" (§5.6.1), and bit 10 of `hedeleg` is read-only 0, so it always reaches HS-mode. Measured here: `scause=0xa` ("riscv64-b-opensbi"). The specification draws the consequence: "An HS-mode hypervisor is expected to implement the SBI for its VS-mode guest" (Chapter 5, introduction); the SBI's implementation may be "some hypervisor executing in hypervisor-mode (HS-mode)", whose "virtual harts represent the VS-mode guest contexts" (`riscv-sbi` Chapter 1).
- *Interrupts and the core's timer.* HS-mode is more privileged than VS-mode (§5.1), so by §3.1.6.1 its interrupts stay enabled while a guest runs (*reasoning* from the two). Measured here: the supervisor timer interrupt, `scause=0x8000000000000005`, was taken in HS-mode from the guest ("riscv64-b-opensbi"); `hideleg`'s S-level bits are read-only 0 (§5.2.2), so the core's own interrupts cannot be handed to a guest.
- *Some instructions,* as virtual-instruction exceptions when the core sets them: `WFI` with `hstatus.VTW`, `SRET` with `VTSR` (§5.2.1).

**What the core saves.** No hardware structure holds a guest. *Reasoning,* from §5.2: the general-purpose registers, `sepc` and `hstatus` for the return, the VS CSRs (`vsstatus`, `vsatp`, `vstvec`, `vsepc`, `vscause`, `vstval`, `vsscratch`, `vsie`, `vstimecmp`), `hgatp`, `hvip`, `htimedelta`, `hedeleg` and `hideleg` if they differ per guest, and the floating-point and vector state; and `senvcfg`, `scounteren` and `scontext`, which have no VS copy: "Hypervisor software is expected to manually swap the contents of these registers" (§5.2). `hgatp` carries a VMID (up to 14 bits) that tags translations per guest (§5.2.10, §5.5.3). The G-stage root table is 16 KiB, and G-stage leaf entries need U set, since G-stage accesses count as user accesses (§5.5.1); the spike did both from the start (same log, surprise "G-stage leaves need U=1").

**Multicore.** Guest interrupt files and `GEILEN` are per hart (`riscv-aia` §3.1). *Reasoning:* a virtual hart bound to a guest interrupt file lives on that hart while it runs, so moving it is an explicit step. `HFENCE.GVMA` and `HFENCE.VVMA` act like `SFENCE.VMA` (`riscv-isa-manual` Vol. II §5.3.2), which is local to the hart (§4.2.1); a guest asks for remote fences and IPIs through SBI (`riscv-sbi` Chapters 7 and 8) and starts virtual harts through HSM (Chapter 9), all of which reach the core, and SBI has remote `HFENCE.GVMA` calls for the core's own use (§8.4, §8.5).

**Firmware calls the core can intercept (*authority at boot*).**

- *Every guest firmware call is the core's.* Above: VS `ecall` cannot be delegated to the guest, and the core implements the SBI its guests see.
- *M-mode still decides.* Guest-page faults "may be delegated" by M-mode to HS only (§5.5.2); OpenSBI did, and the log reads its `medeleg` value as delegating bits 20, 21 and 23 ("realised machine"; bits 10 and 22 are set in the same value, *reasoning*). With `mstatus.TVM` 1, HS-mode access to `hgatp` traps to M-mode (§5.2.10), and PMP is "in effect regardless of virtualization mode" (§5.5). The H bit is bit 7 of `misa`, which implementations are encouraged not to hardwire (Chapter 5, introduction); *reasoning:* so firmware may be able to switch H off. Whether vendor firmware on the H-capable boards delegates as OpenSBI does was not checked: *unverified*.

**Second-stage translation, delivered interrupts and exits.**

- *Second-stage translation:* the G-stage, through `hgatp`, with modes Sv39x4, Sv48x4 and Sv57x4 (§5.2.10, §5.5.1). Measured here with Sv39x4 (mode 8) ("realised machine", "riscv64-b-opensbi"). H appears on the SpacemiT K3 and UltraRISC DP1000 ([goals-and-hardware §3.4](../goals-and-hardware/3c-riscv64.md#34-riscv64)).
- *Virtualization-delivered interrupts.* Without AIA, the core injects them by writing `hvip` (§5.2.3). With AIA, an IMSIC can have guest interrupt files, one per `GEILEN` (`riscv-aia` §1.3.2, §3.1); `hstatus.VGEIN` selects which one the running guest sees, and to the guest it is indistinguishable from a real supervisor file (§6.1). A device's message-signalled interrupts can then reach a guest without the core, through an APLIC that forwards them or an IOMMU that translates MSI addresses (§6.1, §6.1.1, Chapter 8); a PLIC or APLIC itself "must be emulated for a virtual machine by the hypervisor" (§6.1). `GEILEN` may be zero (`riscv-isa-manual` Vol. II §5.2.4). Guest interrupt files are on the K3 only among the boards surveyed; QEMU's `virt` accepts `aia-guests` 0 to 7 ([goals-and-hardware §3.4](../goals-and-hardware/3c-riscv64.md#34-riscv64)).
- *Exits* are traps to HS-mode, sorted by `scause` (§5.6.1). *Reasoning:* `htinst` may give a transformed copy of the trapping instruction (§5.2.9, §5.6.3), which spares the core reading guest memory to decode it; whether QEMU fills it was not checked.

**Option C on riscv64: the core as a guest.** If the core runs in VS-mode under another hypervisor, option A works as there (*reasoning*), but option B needs that hypervisor to emulate the H extension: "RISC-V nested virtualization requires an L0 hypervisor (running in hypervisor-mode) to trap-and-emulate the RISC-V H-extension" (`riscv-sbi` Chapter 15). The SBI nested acceleration extension lets the two share memory to batch CSR accesses and fences (same chapter, §15.1 to §15.4). There is no VHE-like variant: the H extension is "designed to be efficiently emulable" by an S-mode hypervisor trapping into M-mode (`riscv-isa-manual` Vol. II Chapter 5, introduction).

### What QEMU shows

QEMU 11.1.3 on the development Mac, TCG only, OpenSBI as firmware (`-bios default`), two runs with the same four checks. Both passed ([this note's log](../../chunks/009-privilege-model/log.toml) 2026-12-06).

- **Option A** (`-M virt -cpu rv64,h=false`): core in S-mode, `ecall` from U (cause 8), load page fault (13), supervisor timer taken from U. "riscv64-a-opensbi".
- **Option B** (`-M virt -cpu rv64,h=true`, feature `hext`): core in HS-mode, `ecall` from VS (10), load guest-page fault (21) with the address in `htval`, supervisor timer taken from VS. "riscv64-b-opensbi".
- **The realised machine** (devicetree and OpenSBI banner): base ISA `rv64imafdch` with `sstc`; the MMU allows Sv57, so Sv39 and Sv39x4 are available ("realised machine"). The default CPU has H on, so option A needs `h=false` (above).
- **Not run:** more than one hart, AIA guest interrupt files (`aia-guests`), `hvip` injection, delegation to the guest through `hedeleg` and `hideleg` (the spike sets both to 0), the guest's own `vstimecmp`, and nested virtualization.
