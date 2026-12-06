# Privilege model: where the core and the guests run

Status: Draft (2026-12-06). Reference: not a decision.

> **Provenance.** Written on 2026-12-06 from primary sources: the specifications in [`reference/text/`](../../reference/README.md), cited by document id, version and section (`intel-sdm` 325462-093; `amd-apm` 4.11, whose Volume 2 is revision 3.46 of October 2026), and QEMU's own source where a manual cannot say what QEMU does. "Measured here" points to a command and its output in a chunk log: [M0.1](../chunks/001-dev-environment/log.md), [M1.7](../chunks/005-goals-hardware-baseline/log.md) or [this note's log](../chunks/009-privilege-model/log.md), each by date and entry name. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. Nothing is taken from the seed conversation. The note records options; the decision is an ADR's.

## 1. In plain words

A processor runs code at different levels of privilege. Code at the top level can change anything: which memory each program sees, which device it may touch, when a timer interrupts it. Code lower down can only do what the level above allows, and when it tries something it is not allowed, the processor stops it and hands control upward.

This project calls the one piece of code it fully trusts the **core** (the exokernel). Everything else, the microkernels and library operating systems built on top of it, are **guests**. The core's job is to hand out the machine (memory, processor time, devices) to the guests and to take it back, while the guests decide how to use what they were given. The question of this note is which privilege level the core sits at, and which one the guests get.

An analogy: the core is the manager of a building, the guests are tenants.

- **Option A, tenants in rooms.** The manager lives on the privileged level ("kernel mode"); each tenant lives in an ordinary room ("user mode"). A tenant cannot fit a lock or move a wall; for every key (every page of memory mapped into its address space) it asks the manager, who checks the request and fits the key. This is how a classic operating system treats its programs; the original exokernel ran its library operating systems this way too, and on x86 they changed page tables by system call ([goals-and-hardware §2](goals-and-hardware.md#2-prior-work), Xok 1997 §5.1).
- **Option B, tenants with flats.** The manager moves up one more level, to a floor that processors added for running virtual machines ("virtualization mode"). Each tenant now gets a whole flat with its own front door: inside it, the tenant runs its own kernel mode, sets its own internal locks (its own page tables) and handles most of its own problems without calling the manager. The manager still owns the outer walls: a second layer of address translation, which the manager alone controls, decides which real memory each flat contains, and certain actions (touching a device, an outside interrupt, a timer the manager set) still bring the manager in. A trip to the manager is called an *exit*.
- **Option C, variants of B.** On aarch64 the manager can run as an ordinary kernel on the virtualization floor (VHE); and on any architecture the whole building may itself sit inside someone else's virtual machine, so the core is a guest of another hypervisor.

In both A and B some code is still above the core: firmware that ran before it and firmware that stays resident (the "trusted roles" of [goals-and-hardware §1](goals-and-hardware.md#1-goals-and-trust)). Neither option removes that; they differ in which firmware calls the core can see and stop.

Sections 2 to 4 take each architecture in turn: what a guest can do by itself under each option, what it must ask the core for, what the core must save when it switches between guests, which firmware calls the core can intercept, and what QEMU on the development Mac shows.

## 2. x86_64

x86_64 has four privilege *rings*, 0 (most privileged) to 3 (least); operating systems use ring 0 for the kernel and ring 3 for programs. Intel (VMX) and AMD (SVM) each added a separate virtualization mode on top, with different instructions and control structures but the same idea: a host that runs guests, and guests that run their own ring 0 under the host's rules. Neither virtualization mode can be run on the development Mac (section "What QEMU shows" below), so this section rests on the manuals.

### Option A

*Core in ring 0, guests in ring 3.*

**What a ring-3 guest can do by itself.** Any instruction that is not privileged, on memory the core mapped for it. Paging distinguishes only two kinds of access: those made with CPL < 3 are supervisor-mode, those at CPL 3 user-mode (`intel-sdm` 325462-093 Vol. 3A §4.2), so rings 1 and 2 would be treated as supervisor by paging; ring 3 is the one level paging separates from the core (*reasoning*, from that section). AMD describes the same four levels, with level 3 for "application software" that is "normally prevented from directly accessing most processor and system resources" (`amd-apm` 4.11 Vol. 2 §4.9.1).

**What it must ask the core for.**

- *Memory.* Loading CR3, the other control registers, the descriptor tables (LGDT, LIDT, LTR) and INVLPG are privileged instructions that raise #GP at CPL > 0 (`intel-sdm` Vol. 3A §6.9). So a guest cannot install its own page tables or its own interrupt table; every mapping goes through the core. *Reasoning:* the core must also not map the page-table pages writable into the guest, or the guest could point an entry at any frame; this is why the exokernel checks a *secure binding* when it is made ([goals-and-hardware §2](goals-and-hardware.md#2-prior-work), 1995 pp. 4-5).
- *Faults and interrupts.* Page faults are exception 14 (`intel-sdm` Vol. 3A §5.7) and, like every exception and interrupt, go through the IDT that the core loaded. The guest sees a fault only if the core passes it back (an upcall; how is #6's interface).
- *Devices.* IN, OUT, CLI and STI need CPL ≤ IOPL, and only ring 0 can change IOPL; the I/O permission bit map in the TSS can open single ports to ring 3 (`intel-sdm` Vol. 1 §20.5.1, §20.5.2). Memory-mapped device registers are reached only if the core maps them (§20.5).
- *Model-specific registers, halting, caches.* RDMSR, WRMSR, HLT, WBINVD and INVD are privileged (`intel-sdm` Vol. 3A §6.9).
- *Calling the core.* SYSCALL is "intended for use by user code running at privilege level 3 to access operating system ... procedures running at privilege level 0", entering at the address in IA32_LSTAR (`intel-sdm` Vol. 3A §6.8.8; `amd-apm` Vol. 2 §6.1.1).

**Preemption.** The core's local APIC timer interrupt arrives through the core's IDT; a ring-3 guest cannot mask interrupts, because CLI and STI are I/O-sensitive and POPF silently leaves IF unchanged below IOPL (`intel-sdm` Vol. 1 §20.5.1). *Reasoning:* so the core regains the processor on every tick without any virtualization feature.

**What the core saves on a switch between guests.** *Reasoning,* from the registers above: the general-purpose registers, RIP, RSP and RFLAGS that the interrupt or SYSCALL left, the guest's CR3 (one address space per guest), the FS and GS bases, and the floating-point and vector state (XSAVE area). No hardware structure holds a guest; the core defines its own.

**Firmware calls the core can intercept (*authority at boot*).** The core is the most privileged software outside System Management Mode.

- UEFI runtime services are functions an operating system calls in 64-bit mode with paging on, after preserving their memory (`uefi` 2.11 §2.3.4); ACPI AML runs in the operating system's interpreter with access to memory, I/O and PCI configuration (`acpi` 6.6, Introduction, p. lxiii, as cited in [goals-and-hardware §1](goals-and-hardware.md#1-goals-and-trust)). *Reasoning:* neither is a trap to a higher level; they are code that runs with the privilege of whoever calls it. A ring-3 guest can reach them only if the core maps the runtime memory and grants the ports, so under A the core decides who calls firmware, and the calls the core makes itself are trusted code in ring 0.
- SMIs cannot be intercepted: SMM is entered only by an SMI and runs "transparently to the operating system" (`intel-sdm` Vol. 3C §34.1, as cited in goals-and-hardware §1).

**Virtualization features.** None are used. Second-stage translation, virtualization-delivered interrupts and virtualization exits do not exist in this option: EPT, APICv's posted interrupts and VM exits are all controls of a VMCS, which applies only in VMX non-root operation (`intel-sdm` Vol. 3C §26.3, §26.5), and the SVM counterparts are controls of a VMCB entered by VMRUN (`amd-apm` Vol. 2 §15.5.1). *Reasoning:* a call to the core is a SYSCALL and a return, with no VM exit; no cost was measured here.

### Option B

*Core in VMX root operation (Intel) or as the SVM host (AMD); guest kernels in VMX non-root operation or SVM guest mode, at their own ring 0.*

**What a guest kernel can do by itself.** Intel: "Because VMX operation places restrictions even on software running with current privilege level (CPL) 0, guest software can run at the privilege level for which it was originally designed" (`intel-sdm` Vol. 3C §26.3). Which of its privileged instructions reach the core is set per guest by the core:

- *Page tables.* With EPT enabled, the guest's CR3 and page tables translate linear addresses to guest-physical addresses, and EPT then translates every guest-physical address, including those of the guest's page-table entries, to a physical one (`intel-sdm` Vol. 3C §31.3.1). MOV to CR3 exits only if the core sets "CR3-load exiting" (§28.1.3). So a guest kernel builds and switches its own address spaces without asking. AMD: nested paging does the same, with guest page faults delivered to the guest as #PF and nested-table faults as #VMEXIT(NPF) (`amd-apm` Vol. 2 §15.25.7).
- *Exceptions and system calls.* An exception causes a VM exit only if its bit in the exception bitmap is set (`intel-sdm` Vol. 3C §28.2), so the guest can handle its own page faults and other exceptions through its own IDT. SYSCALL is not among the instructions listed as causing VM exits (§28.1.2, §28.1.3); *reasoning:* the guest's own programs call the guest kernel without the core.
- *Descriptor tables, HLT, MSRs, I/O ports.* Each exits only if the core asks: "descriptor-table exiting", "HLT exiting", the MSR bitmaps and the I/O bitmaps (`intel-sdm` Vol. 3C §28.1.3, §27.6.4, §27.6.9). SVM has the equivalent intercepts, an I/O permissions map and MSR intercepts (`amd-apm` Vol. 2 §15.9 to §15.11).

**What it must ask the core for.**

- *Memory* (the EPT or nested page tables): an access the second stage does not allow is an EPT violation and a VM exit (`intel-sdm` Vol. 3C §31.3.1, §31.3.3); on AMD a #VMEXIT(NPF) (`amd-apm` Vol. 2 §15.25.7).
- *Some instructions always:* CPUID, INVD, XSETBV and the VMX instructions, including VMCALL, the call to the core, exit unconditionally (`intel-sdm` Vol. 3C §28.1.2). On AMD the call is VMMCALL (`amd-apm` Vol. 2 §15.18).
- *Physical interrupts and the core's timer:* an external interrupt exits if "external-interrupt exiting" is set (`intel-sdm` Vol. 3C §28.2), and the VMX-preemption timer counts down in non-root operation and exits at zero (§28.5.1). On AMD, the INTR intercept takes physical interrupts to the host (`amd-apm` Vol. 2 §15.13.1). *Reasoning:* the core keeps preemption as in A, through either mechanism.
- *Interrupts for the guest:* the core injects them on entry (`intel-sdm` Vol. 3C §29.6; `amd-apm` Vol. 2 §15.20), or, with the optional features below, hardware delivers them.

**What the core saves.** A VMCS per virtual processor holds the guest-state area (CR0, CR3, CR4, DR7, RSP, RIP, RFLAGS, the segment and descriptor-table registers, and more), loaded on VM entry and stored on VM exit, and a host-state area loaded on exit (`intel-sdm` Vol. 3C §27.4.1, §30.3, §30.5). On AMD, VMRUN loads RAX, RSP, RIP, RFLAGS, the control registers, IDTR and GDTR and other listed state from the VMCB and saves host state at VM_HSAVE_PA; VMSAVE and VMLOAD move FS, GS, TR, LDTR, KernelGsBase and the SYSCALL and SYSENTER MSRs (`amd-apm` Vol. 2 §15.5.1, §15.5.2). *Reasoning,* from those lists: the remaining general-purpose registers (all but RSP on Intel; all but RAX and RSP on AMD) and the floating-point and vector state are not in either structure, so the core saves them itself, as in A. In addition the core keeps a second-stage table per guest. TLB entries can be tagged per guest so a switch need not flush them: VPIDs on Intel (`intel-sdm` Vol. 3C §31.1), ASIDs on AMD (`amd-apm` Vol. 2 §15.5.1, "The address space ID (ASID) to use while running the guest").

**Multicore.** "No VMCS should ever be active on more than one logical processor"; moving one requires VMCLEAR on the first processor before VMPTRLD on the second (`intel-sdm` Vol. 3C §27.11.1). *Reasoning:* a guest's virtual processor is bound to one physical processor at a time, and moving it is an explicit step in the core's scheduler.

**Firmware calls the core can intercept (*authority at boot*).**

- *Whether B exists at all is firmware's choice.* VMXON raises #GP unless firmware has set the lock bit of IA32_FEATURE_CONTROL with VMX enabled, and once locked the MSR "cannot be modified until a power-up reset"; "System BIOS can use this bit to provide a setup option for BIOS to disable support for VMX" (`intel-sdm` Vol. 3C §26.7). On AMD, VM_CR.SVMDIS makes EFER.SVME unwritable, and once VM_CR.LOCK is set those bits cannot be changed except through the SVM_KEY MSR (`amd-apm` Vol. 2 §15.30.1).
- *UEFI runtime services and ACPI AML:* as in A, they are code the core runs or lets a guest run (*reasoning*). In addition, a guest kernel's port, MSR and memory accesses, including those a firmware routine makes on its behalf, can be made to exit through the I/O bitmaps, MSR bitmaps and second stage (sources above). *Reasoning:* so the core can let a guest call firmware and still see the hardware accesses that result.
- *SMIs.* Intel, under the default treatment: SMI delivery saves an indication of VMX operation and the current VMCS pointer, leaves VMX operation and enters SMM (`intel-sdm` Vol. 3C §34.14.1); the core does not intercept it. A "dual-monitor treatment", in which entering and leaving SMM are VM exits and entries under a separate SMM monitor, also exists (§34.15, §28.5.1); who sets it up was not read and is *unverified*. AMD: the host can intercept SMIs ("By intercepting SMIs, the VMM can gain control before the processor enters SMM", `amd-apm` Vol. 2 §15.22.2), but "The SMI intercept is ignored when HWCR[SMMLOCK] is set" (§15.13.3), and if firmware has set SMMLOCK the VMM "is unable to move them or insert its own SMM hypervisor" (§15.22.3). Whether client firmware sets SMMLOCK was not checked: *unverified*.

**Second-stage translation, delivered interrupts and exits** (the three items [goals-and-hardware §4](goals-and-hardware.md#4-decisions-expensive-to-reverse) leaves to this note):

- *Second-stage translation* exists in this option: EPT (`intel-sdm` Vol. 3C §31.3) and nested paging, which AMD calls "an optional feature of SVM and ... not available in all implementations" (`amd-apm` Vol. 2 §15.25.13). Product availability on client parts is sourced in [goals-and-hardware §3.2](goals-and-hardware.md#32-x86_64).
- *Virtualization-delivered interrupts* exist as optional features: APIC virtualization and posted-interrupt processing, in which interrupts with the notification vector are recorded as pending on the virtual-APIC page without the core (`intel-sdm` Vol. 3C Chapter 32, §32.6), and AMD's AVIC, which gives a guest "access to performance-critical interrupt controller registers" and accelerates interrupts between virtual processors (`amd-apm` Vol. 2 §15.29.1). Which client parts have them is in goals-and-hardware §3.2 (APICv on Intel's datasheet; AVIC set in one AMD dump and clear in another).
- *Exits* are the mechanism of the option (`intel-sdm` Vol. 3C §28.1, §28.2; `amd-apm` Vol. 2 §15.7 to §15.14). On AMD, the next instruction's address is saved on instruction, MSR and I/O intercepts only if CPUID reports NRIPS (`amd-apm` Vol. 2 §15.7.1); *reasoning:* without it the core must find the length of an intercepted instruction itself to step over it.
- *What exits do not cover:* RDRAND and RDSEED can be made to exit under VMX, and no RDRAND intercept was found in SVM's table ([goals-and-hardware, *Interposition*](goals-and-hardware.md#interposition)).

**Option C on x86_64: the core as a guest of a hypervisor.** If the core itself runs in VMX non-root operation (under KVM in a cloud machine, say), the host hypervisor is above it, in role B of the trusted roles. Option A then works as on bare hardware (*reasoning*: A uses no VMX instruction). Option B needs the host to offer nested virtualization: every VMX instruction exits unconditionally in non-root operation (`intel-sdm` Vol. 3C §28.1.2), so the host must emulate the core's VMLAUNCH, VMRESUME and VMCS accesses; VMCS shadowing lets non-root VMREAD and VMWRITE reach a shadow VMCS without an exit (§27.10). On AMD a guest's VMRUN is always intercepted, since VMRUN with the VMRUN intercept bit clear is illegal guest state (`amd-apm` Vol. 2 §15.5.1, consistency checks), and §15.33 lists features for nested virtualization (VMSAVE and VMLOAD virtualization, virtual GIF). Whether a given cloud offers nested virtualization is a property of that provider and was not checked: *unverified*.

### What QEMU shows

QEMU on the development Mac (an Apple M4 Pro, QEMU 11.1.3) runs x86_64 only by translation (TCG), never accelerated. So nothing about x86_64 timing, and nothing about Intel's virtualization mode, can be tested here.

- **Accelerator.** `qemu-system-x86_64 -accel help` lists only `tcg` (measured here, M0.1 log 2026-11-27; [dev-environment](dev-environment.md#accelerators)).
- **Option A.** Needs no virtualization feature, and TCG's `max` CPU has the protection features A relies on (SMEP, SMAP, NX, a local APIC; measured here, M1.7 log 2026-11-29, entries "x86 TCG max model" and "x86 TCG local APIC"; [goals-and-hardware §3.2](goals-and-hardware.md#32-x86_64)). No x86_64 core has been run here, so a ring-3 guest, a system call and a timer preemption under TCG have not been exercised: *unverified* until the first x86_64 boot.
- **Option B, Intel.** TCG has no VMX: `-cpu max,+vmx` prints "TCG doesn't support requested feature: CPUID[eax=01h].ECX.vmx [bit 5]" and boots without it (measured here, M0.1 log 2026-11-27, "Step 7 boots"; again M1.7 log 2026-11-29, "x86 TCG warnings"). It cannot be run on this machine. Other places that might run it (Bochs built with VMX, CI runners with KVM) are listed with what is unknown in [dev-environment](dev-environment.md#the-x86-vt-x-gap).
- **Option B, AMD.** TCG's `max` CPU reports `svm`, `npt` and `vgif` true and `avic` and `nrip-save` false, with vendor "AuthenticAMD" (measured here, M1.7 log 2026-11-29, "x86 TCG max model"); `+svm` and `+npt` print no warning ("x86 TCG warnings"). QEMU 11.1.3's source has a TCG implementation of SVM: `helper_vmrun`, `do_vmexit`, `helper_vmload` and `helper_vmsave` in `target/i386/tcg/system/svm_helper.c`, with a branch for nested paging, and several FIXME comments (measured here, [this note's log](../chunks/009-privilege-model/log.md) 2026-12-06, "QEMU TCG SVM code"). Whether a guest under it runs correctly, with nested paging, interrupt interception and the preemption a core needs, is *unverified*: no SVM guest has been run, and a read-only query cannot show it. *Reasoning:* `nrip-save` false means a core tested under TCG must decode instruction lengths itself, or test for NRIPS and fall back; and `avic` false means delivered interrupts cannot be tested here.
- **Option C.** Under TCG the whole x86_64 machine is emulated, so the core is in effect QEMU's guest; that says nothing about nested virtualization under a real hypervisor (*reasoning*).

## 3. aarch64

Arm numbers its privilege levels the other way round from x86: *exception levels* EL0 (programs) to EL3 (resident firmware), with "EL1 OS kernel" and "EL2 Hypervisor" between (`arm-arm` DDI 0487 M.d §D1.1, §D1.1.3.4). A level can trap or redirect what the levels below it do, and a register's name carries the lowest level that may touch it (`TTBR0_EL1` is out of reach from EL0; §A1.3.3). Both options run on the development Mac, under translation (TCG) and, for option B, under Apple's hypervisor (HVF), so this section rests on the manual and on measured runs. Interrupt-controller claims cite `arm-gic` IHI 0069H.b (GICv3 and GICv4); firmware calls cite `arm-psci` DEN0022F.b (PSCI 1.3) and `arm-smccc` DEN0028 1.7-EAC1. Those three were read from the PDFs in `reference/files/` with `pdftotext -layout`, since `reference/text/` has no copy ([this note's log](../chunks/009-privilege-model/log.md) 2026-12-06, "step 5 Arm PDFs").

### Option A

*Core at EL1, guests at EL0.*

**What an EL0 guest can do by itself.** Any unprivileged instruction, on memory the core mapped for it. It cannot write `TTBR0_EL1`: the write's pseudocode makes an access at EL0 UNDEFINED (`arm-arm` §D24.2.208), and the same holds for `VBAR_EL1`, the vector base (§D24.2.213). So, as on x86, a guest installs neither its own page tables nor its own exception vectors.

**What it must ask the core for.**

- *Memory and faults.* Every mapping is the core's. A fault on a page the core did not map is a Data Abort taken to EL1. Measured here: the guest's load from an unmapped address trapped with `esr=0x92000006`, `far=0x40600000`, `dfsc=0x6` (EC 0x24, Data Abort from a lower level; fault status 0b000110, translation fault at level 2: `arm-arm` §D24.2.44) ([this note's log](../chunks/009-privilege-model/log.md) 2026-12-06, "aarch64-a-tcg").
- *Calling the core.* `SVC` from EL0 goes to EL1; measured here as `esr=0x56000000`, EC 0x15, SVC (same entry). `HVC` "instructions are always UNDEFINED at EL0" and "SMC instructions are UNDEFINED at EL0" (`arm-arm` §D24.2.61, fields HCD and TSC), so a guest has no path to firmware except through the core.
- *Interrupt masking and timers.* With `SCTLR_EL1.UMA` 0, an EL0 access to the interrupt mask bits (`DAIF`) traps to EL1 (§D24.2.174), and `CNTKCTL_EL1.EL0PTEN` 0 traps EL0 access to the physical timer (§D24.10.15).

**Preemption.** The core's timer interrupt is routed to EL1. Measured here: the guest at EL0 was interrupted by the EL1 physical timer, `irq intid=0x1e` (interrupt 30) ("aarch64-a-tcg"). One detail had to be found by running it: an interrupt routed to EL1 can be masked by `PSTATE.I` while the guest runs, so the core must enter the guest with the mask bits clear in `SPSR_EL1`. The first run entered with them set and the timer stayed pending, never taken (measured here, same log, 2026-12-06 surprise "option A: the timer was pending in the GIC"). The manual says the same: an interrupt whose target is EL1 can be masked by PSTATE; one whose target is EL2, with `E2H` or `TGE` 0, cannot (`arm-arm` §D1.4.6.4, rule RXBYXL). *Reasoning:* with `UMA` 0 the guest cannot set the mask again, so the core keeps preemption without any virtualization feature.

**What the core saves.** *Reasoning,* from the registers above: X0 to X30, `SP_EL0`, the return address and saved state the exception left in `ELR_EL1` and `SPSR_EL1`, the guest's `TTBR0_EL1` (whose bits [63:48] hold an ASID, so a switch need not flush the TLB: §D24.2.208), the EL0 thread register `TPIDR_EL0`, and the floating-point and SIMD registers. No hardware structure holds a guest.

**Multicore.** *Reasoning:* nothing per guest is tied to a processor beyond the registers above, so the core may run a guest on any core. TLB maintenance instructions with the IS suffix reach "all TLBs in the Inner Shareable domain" (`arm-arm` §D8.17.5), but at EL0 a guest cannot issue them, so shootdowns on unmap are the core's work.

**Firmware calls the core can intercept (*authority at boot*).** PSCI (power, starting and stopping cores) and other firmware services are calls by `SMC` to EL3 or `HVC` to EL2 (`arm-smccc` §2.1, §2.2). A guest at EL0 can make neither (above), so all firmware calls are the core's own. Under A the core sits below EL2, so whatever holds EL2 is above it, and the core's own `HVC` calls go there: on Snapdragon X EL2 is held by Gunyah, while the Rockchip and Raspberry Pi 5 boards start the operating system at EL2 ([goals-and-hardware §3.3](goals-and-hardware.md#33-aarch64)). *Reasoning:* option A on a board that starts at EL2 means the core leaves EL2 empty or puts a minimal stub there, and that stub is code the core trusts.

**Second-stage translation, delivered interrupts and exits.** None are used. Stage 2 applies only when `HCR_EL2.VM` is 1, virtual interrupts only when `HCR_EL2.IMO` is 1 and `TGE` 0 (`arm-arm` §D24.2.61), and both are set by EL2, which A does not use. A call to the core is an `SVC` and an `ERET`.

### Option B

*Core at EL2 (non-VHE, `HCR_EL2.E2H` 0), guest kernels at EL1 with their programs at EL0, behind stage-2 tables.*

**What a guest kernel can do by itself.** EL2 is there to support "the virtualization of EL0 and EL1" (`arm-arm` §D1.1): the guest kernel runs at the level it was written for.

- *Page tables.* Stage 1 translates a virtual address to an intermediate physical address (IPA), and stage 2, owned by EL2, translates the IPA to a physical one (§D8.1, rule RKXSMJ); the addresses of the guest's own stage-1 table entries are themselves translated by stage 2 (§D8.2, RRZHGL). A write to `TTBR0_EL1` at EL1 traps to EL2 only if the core sets `HCR_EL2.TVM` (§D24.2.208, §D24.2.61). So a guest builds and switches its own address spaces without asking.
- *Exceptions and system calls.* The guest's programs call it with `SVC` to EL1 through the guest's own `VBAR_EL1`; *reasoning:* this needs the core only if the core sets `HCR_EL2.TGE`, which sends every exception meant for EL1 to EL2 (§D24.2.61) and is not used for a guest.
- *Waiting, cache and TLB maintenance, timers.* `WFI` exits only with `HCR_EL2.TWI` (§D24.2.61); the EL1 physical timer exits only if `CNTHCTL_EL2.EL1PCEN` traps it (§D24.10.2); the virtual timer runs offset by `CNTVOFF_EL2`, which the core sets (§D24.10.27).

**What it must ask the core for.**

- *Memory.* An IPA the stage-2 tables do not map is a Data Abort to EL2, with the faulting IPA in `HPFAR_EL2` (`arm-arm` §D24.2.75). Measured here: the guest's load trapped to EL2 with `esr=0x93c28006`, `far=0x40600000`, `hpfar=0x406000`; `HPFAR_EL2`'s field holds IPA bits [55:12] at bits [47:4], so this is IPA 0x40600000 ([this note's log](../chunks/009-privilege-model/log.md) 2026-12-06, "aarch64-b-tcg"; the same under HVF, "aarch64-b-hvf").
- *Calling the core.* `HVC` from EL1 goes to EL2 (`arm-smccc` §2.2); measured here as `esr=0x5a000000`, EC 0x16, HVC ("aarch64-b-tcg", "aarch64-b-hvf"). That `HVC` exists at all is firmware's choice: with `SCR_EL3.HCE` 0 it is UNDEFINED (`arm-arm` §D24.2.168).
- *Physical interrupts and the core's timer.* With `HCR_EL2.IMO` 1 (and `TGE` 0) physical IRQs are taken to EL2 (§D24.2.61) and, by RXBYXL above, cannot be masked by the guest. Measured here: the EL2 physical timer interrupted the guest kernel at EL1, `irq intid=0x1a` (interrupt 26), under TCG and HVF ("aarch64-b-tcg", "aarch64-b-hvf"). The spike enters the guest with its mask bits set and the interrupt is still taken, unlike option A (`spikes/privilege-model/src/aarch64.rs`, the `spsr` of `0x3c5`).
- *Device registers.* The GIC does not virtualize its distributor, redistributor or ITS registers; "the hypervisor must" make guest accesses to them stage-2 Data Aborts and emulate them (`arm-gic` IHI 0069H.b §6.1). A guest's write to send an interrupt to another processor (`ICC_SGI1R_EL1`) traps to EL2 (§6.2).

**What the core saves.** Arm has no hardware structure like a VMCS. *Reasoning,* from the registers named above: the general-purpose registers, `ELR_EL2` and `SPSR_EL2`, and the whole EL1 context the guest owns (`SCTLR_EL1`, `TTBR0_EL1` and `TTBR1_EL1`, `TCR_EL1`, `VBAR_EL1`, `ELR_EL1`, `SPSR_EL1`, `ESR_EL1`, `FAR_EL1`, `SP_EL1` and the rest), the floating-point and SIMD registers, the guest's virtual timer and `CNTVOFF_EL2`, and the GIC virtual interface state (the List registers and active priorities, `arm-gic` §6.2, §6.3.2); the GIC specification says EL2 "saves and restores the vPE's interrupt state" (§6.1). Per guest the core also keeps stage-2 tables, whose base goes in `VTTBR_EL2` with a VMID in bits [63:48] that tags TLB entries per guest (`arm-arm` §D24.2.224). With FEAT_NV2, register accesses can be redirected to memory at `VNCR_EL2` (§A2.2.5, §D8.14.6); that is a nested-virtualization feature (option C), not B's.

**Multicore.** The List registers are in each processor's CPU interface, between 1 and 16 of them as IMPLEMENTATION DEFINED (`arm-gic` §12.4.9, `ICH_VTR_EL2.ListRegs`). *Reasoning:* as on x86, a virtual processor's interrupt state lives in one physical processor's registers while it runs, so moving it is an explicit save and restore. A guest's inter-processor interrupts trap (above), so the core delivers them; a guest's `CPU_ON` to start a virtual processor is a PSCI call the core handles (next paragraph). Broadcast TLB maintenance at EL1 reaches the Inner Shareable domain (`arm-arm` §D8.17.5); *reasoning:* the VMID keeps one guest's invalidations from touching another's entries.

**Firmware calls the core can intercept (*authority at boot*).**

- *Guest PSCI calls end at the core.* `HCR_EL2.TSC` traps EL1's `SMC` to EL2 (EC 0x17) (`arm-arm` §D24.2.61), and `HVC` from EL1 goes to EL2 regardless. PSCI requires that "it must be possible to trap interface calls made by the EL1 kernel context to the hypervisor (EL2)" (`arm-psci` §3.4); under a type 1 hypervisor guests see a virtual view of the cores and their calls "effectively terminate at the hypervisor" (§3.6); `CPU_SUSPEND`'s entry point is an IPA in a guest, so "the hypervisor must trap the call" (§5.4.3). So under B the core is the PSCI provider for its guests. If EL3 is not implemented, whether `SMC` traps or is UNDEFINED is IMPLEMENTATION DEFINED (§D24.2.61, TSC). QEMU `virt` tells a guest to use `hvc` by default and `smc` with `virtualization=on` ([goals-and-hardware §3.3](goals-and-hardware.md#33-aarch64)).
- *What stays above the core.* EL3 firmware: the core's own `SMC` calls go there, and EL3 decides through `SCR_EL3.HCE` whether `HVC` exists (§D24.2.168). Whether EL2 exists at all is IMPLEMENTATION DEFINED (§D1.1). Whether shipping firmware sets `HCE` on the target boards was not read: *unverified*, though the boards that start the operating system at EL2 make it likely (*reasoning*).

**Second-stage translation, delivered interrupts and exits.**

- *Second-stage translation* is part of EL2: `HCR_EL2.VM` enables it for the EL1&0 regime, configured by `VTCR_EL2` and `VTTBR_EL2` (`arm-arm` §D24.2.61, §D24.2.223, §D24.2.224). Measured here under TCG and HVF (above).
- *Virtualization-delivered interrupts.* GICv3: the core makes a virtual interrupt pending by writing a List register, which can be tied to a physical SPI or PPI, and the guest acknowledges and ends it through the ordinary `ICC_*_EL1` registers without an exit (`arm-gic` §6.2, §6.3.1); `HCR_EL2.VI` raises a virtual IRQ without the GIC (`arm-arm` §D24.2.61). GICv4 presents virtual LPIs from an ITS directly to a running virtual processor, with doorbells for one not running (`arm-gic` §6.1, §6.2, §7.2). HVF refuses the ITS and GICv4; GICv4 runs here only under TCG ([goals-and-hardware §3.3](goals-and-hardware.md#33-aarch64)).
- *Exits* are exceptions to EL2, sorted by `ESR_EL2`'s class: 0x15 SVC, 0x16 HVC, 0x17 SMC, 0x18 trapped register access, 0x24 Data Abort from a lower level (`arm-arm` §D24.2.45). "A64 instructions have a fixed length of 32 bits" (`arm-arm` §B2.9.2); *reasoning:* so the core steps over a trapped instruction without decoding its length (the issue AMD's NRIPS solves on x86).

**Option C on aarch64: VHE, and the core as a guest.**

- *VHE.* FEAT_VHE adds `HCR_EL2.E2H` and lets an operating system run at EL2 with its programs at EL0 ("enhanced support for a Type 2 hypervisor", `arm-arm` §D8.13, IQJTJN; ISSMWM). With E2H 1, accesses named `SCTLR_EL1` or `TTBR0_EL1` at EL2 reach the `_EL2` registers (§D8.13.2, Table D8-113), and the guest's real EL1 registers are reached as `_EL12` (§D8.13.3, RPHHPL); with `{E2H, TGE}` `{1, 1}` EL0 runs in the EL2&0 regime (RVMWQQ). For this project that is option B with the core also able to run programs of its own at EL0 under EL2. FEAT_VHE is mandatory from Armv8.1 when EL2 is implemented (§A2.2.2).
- *nVHE may stop being available.* "HCR_EL2.E2H is RES1 unless FEAT_E2H0 is implemented. Arm deprecates setting HCR_EL2.E2H to 0" (§D8.13.1); FEAT_E2H0 is optional, and its absence means "EL2 host mode always enabled" (§A2.2.2). Meanwhile HVF's nested virtualization on this Mac is nVHE only ([dev-environment](dev-environment.md#hvf-nested-virtualisation-el2)). *Reasoning:* a core that must run both here and on parts without FEAT_E2H0 handles both E2H settings, for instance by naming its own registers through the redirection above. The spike writes `HCR_EL2` with E2H 0 (`spikes/privilege-model/src/aarch64.rs`) and did not read it back, so whether TCG's `max` CPU kept it 0 is *unverified*.
- *The core as a guest.* With FEAT_NV a host hypervisor at EL2 runs a guest hypervisor at EL1 (§A2.2.4, §D8.14, IFDMLZ); FEAT_NV2 reduces its traps (§A2.2.5). The HVF runs above are this case: the core's EL2 is the one macOS provides ("aarch64-b-hvf"; [dev-environment](dev-environment.md#hvf-nested-virtualisation-el2), which also records that the EL2 virtual timer interrupt is lost; the spike armed the EL2 physical timer, not that one).

### What QEMU shows

QEMU 11.1.3 on the development Mac, three runs of `spikes/privilege-model` with `-M virt,gic-version=3`, each printing four checks (core mode, guest calls the core, fault on unmapped memory, timer preempts the guest). All passed ([this note's log](../chunks/009-privilege-model/log.md) 2026-12-06).

- **Option A, TCG** (`-cpu max -accel tcg`): core at EL1, `SVC` from EL0 (EC 0x15), translation fault at level 2 to EL1, EL1 physical timer (interrupt 30) taken from EL0. "aarch64-a-tcg".
- **Option B, TCG** (`virtualization=on`): core at EL2, `HVC` from EL1 (EC 0x16), stage-2 fault with the IPA in `HPFAR_EL2`, EL2 physical timer (interrupt 26) taken from EL1. "aarch64-b-tcg".
- **Option B, HVF** (`virtualization=on -cpu host -accel hvf`): output identical to TCG. "aarch64-b-hvf".
- **Not run:** VHE (E2H 1), multiple cores, the GIC's virtual interface (List registers), GICv4, and the virtual timers. *Reasoning:* the List registers and virtual timers are where nested HVF has a known gap (above), so they are the first things to test before relying on HVF for option B.

## 4. riscv64

RISC-V has three base privilege modes, U (programs), S (the operating system) and M (firmware, the most privileged), and the H extension splits S into HS, where a hypervisor runs, and two virtualized modes VS and VU for a guest's kernel and programs (`riscv-isa-manual` 20261127 Vol. II §5.1, Table 120). Unlike x86 and Arm, the firmware in M-mode stays resident and is called through a defined interface, the SBI (`riscv-sbi` 3.0, Chapter 1). Both options run on the development Mac under TCG with OpenSBI as the M-mode firmware; there is no RISC-V accelerator here. Interrupt-controller claims cite `riscv-aia` 1.0 (revised 20250312).

### Option A

*Core in S-mode, guests in U-mode.*

**What a U-mode guest can do by itself.** Unprivileged instructions on memory the core mapped. A CSR's address bits [9:8] give the lowest privilege that may access it, and an access from below raises an illegal-instruction exception (`riscv-isa-manual` Vol. II §2.1), so a guest cannot write `satp`, the page-table base (§4.1.11), or `stvec`.

**What it must ask the core for.**

- *Memory and faults.* Every mapping is the core's. Measured here: the guest's load from an unmapped address trapped to the core with `scause=0xd` (load page fault) and `stval=0x80600000` ([this note's log](../chunks/009-privilege-model/log.md) 2026-12-06, "riscv64-a-opensbi").
- *Calling the core.* `ecall` from U-mode; measured here as `scause=0x8` (same entry). It reaches S-mode, not firmware, because M-mode delegated it: all traps go to M-mode unless `medeleg` delegates them (§3.1.8), and OpenSBI's `medeleg` value printed at boot, 0x0000000000f4b509, has bit 8 set ([this note's log](../chunks/009-privilege-model/log.md) 2026-12-06, "realised machine"; that the bit is 8 is *reasoning* from the value).

**Preemption.** Interrupts "for higher-privilege modes, y>x, are always globally enabled regardless of the setting of the global yIE bit" (`riscv-isa-manual` Vol. II §3.1.6.1), so a U-mode guest cannot mask the core's S-mode timer. Measured here: the supervisor timer interrupt (`scause=0x8000000000000005`) was taken from the guest ("riscv64-a-opensbi"). The core armed it through the SBI timer call (`riscv-sbi` §6.1); with Sstc, S-mode can arm `stimecmp` itself (§4.1.12), and OpenSBI reported `sstc` ("realised machine"). Which of the two OpenSBI used underneath was not examined: *unverified*.

**What the core saves.** *Reasoning,* from the registers above: x1 to x31, `sepc` and the `sstatus` bits for the return, the guest's `satp` (which carries an ASID, §4.1.11), and the floating-point and vector state. No hardware structure holds a guest.

**Multicore.** *Reasoning:* as on aarch64 A, a guest may run on any hart. `SFENCE.VMA` "orders only the local hart's implicit references" (§4.2.1), so the core must interrupt other harts to invalidate their TLBs; through SBI that is the RFENCE extension (`riscv-sbi` Chapter 8).

**Firmware calls the core can intercept (*authority at boot*).** A guest's `ecall` reaches the core (above), so a guest can call firmware only through it. Above the core, M-mode keeps real authority: it chooses what to delegate (§3.1.8; "Traps never transition from a more-privileged mode to a less-privileged mode", same section), can trap the core's `satp` writes, `SFENCE.VMA`, `WFI` and `SRET` through `mstatus.TVM`, `TW` and `TSR` (§3.1.6.6), and its physical memory protection (PMP, §3.7) limits what memory the core reaches. The core's own SBI calls (timer, IPIs, remote fences, starting harts with HSM, Chapter 9) are calls into that firmware.

**Second-stage translation, delivered interrupts and exits.** None are used: they are H-extension features (§5.2), and A runs with H absent. On QEMU 11.1.3 that took `-cpu rv64,h=false`, because the default `rv64` CPU has H, and with it the core started in HS-mode and the core-mode check failed ([this note's log](../chunks/009-privilege-model/log.md) 2026-12-06, surprise "`-M virt -bios default` with no `-cpu`").

### Option B

*Core in HS-mode, guest kernels in VS-mode with their programs in VU-mode, behind G-stage tables.*

**What a guest kernel can do by itself.** When V is 1, the VS CSRs stand in for the S CSRs, so a guest kernel's ordinary supervisor instructions work on its own copies (`riscv-isa-manual` Vol. II §5.2).

- *Page tables.* The guest's `vsatp` gives the VS-stage translation, and `hgatp`, owned by HS-mode, gives the G-stage from guest-physical to physical (§5.5, §5.2.18, §5.2.10). Its `satp` writes and `SFENCE.VMA` raise a virtual-instruction exception only if the core sets `hstatus.VTVM` (§5.2.1, §5.6.1).
- *Exceptions and system calls.* The core can hand chosen exceptions to the guest through `hedeleg`, and interrupts through `hideleg` (§5.2.2); ecall from VU (bit 8) and page faults (12, 13, 15) are delegable there (Table 121). *Reasoning:* with those delegated, the guest's programs call the guest kernel without the core.
- *Timer.* With Sstc the guest has its own `vstimecmp`, compared against the time plus `htimedelta` (§5.2.19, §5.2.7).

**What it must ask the core for.**

- *Memory.* A guest-physical address the G-stage does not map is a guest-page fault to HS-mode, with the address shifted right by 2 in `htval` (§5.5.2, §5.2.8). Measured here: `scause=0x15` (21, load guest-page fault), `stval=0x80600000`, `htval=0x20180000`, which shifted left by 2 is 0x80600000 ([this note's log](../chunks/009-privilege-model/log.md) 2026-12-06, "riscv64-b-opensbi"). Guest-page faults (20, 21, 23) and virtual-instruction exceptions (22) cannot be delegated to VS (read-only 0 in `hedeleg`, §5.2.2, Table 121).
- *Calling the core, and firmware.* `ecall` from VS-mode has its own cause, 10, "so they can be delegated separately" (§5.6.1), and bit 10 of `hedeleg` is read-only 0, so it always reaches HS-mode. Measured here: `scause=0xa` ("riscv64-b-opensbi"). The specification draws the consequence: "An HS-mode hypervisor is expected to implement the SBI for its VS-mode guest" (Chapter 5, introduction); the SBI's implementation may be "some hypervisor executing in hypervisor-mode (HS-mode)", whose "virtual harts represent the VS-mode guest contexts" (`riscv-sbi` Chapter 1).
- *Interrupts and the core's timer.* HS-mode is more privileged than VS-mode (§5.1), so by §3.1.6.1 its interrupts stay enabled while a guest runs (*reasoning* from the two). Measured here: the supervisor timer interrupt, `scause=0x8000000000000005`, was taken in HS-mode from the guest ("riscv64-b-opensbi"); `hideleg`'s S-level bits are read-only 0 (§5.2.2), so the core's own interrupts cannot be handed to a guest.
- *Some instructions,* as virtual-instruction exceptions when the core sets them: `WFI` with `hstatus.VTW`, `SRET` with `VTSR` (§5.2.1).

**What the core saves.** No hardware structure holds a guest. *Reasoning,* from §5.2: the general-purpose registers, `sepc` and `hstatus` for the return, the VS CSRs (`vsstatus`, `vsatp`, `vstvec`, `vsepc`, `vscause`, `vstval`, `vsscratch`, `vsie`, `vstimecmp`), `hgatp`, `hvip`, `htimedelta`, `hedeleg` and `hideleg` if they differ per guest, and the floating-point and vector state; and `senvcfg`, `scounteren` and `scontext`, which have no VS copy: "Hypervisor software is expected to manually swap the contents of these registers" (§5.2). `hgatp` carries a VMID (up to 14 bits) that tags translations per guest (§5.2.10, §5.5.3). The G-stage root table is 16 KiB, and G-stage leaf entries need U set, since G-stage accesses count as user accesses (§5.5.1); the spike did both from the start (same log, surprise "G-stage leaves need U=1").

**Multicore.** Guest interrupt files and `GEILEN` are per hart (`riscv-aia` §3.1). *Reasoning:* a virtual hart bound to a guest interrupt file lives on that hart while it runs, so moving it is an explicit step. `HFENCE.GVMA` and `HFENCE.VVMA` act like `SFENCE.VMA` (`riscv-isa-manual` Vol. II §5.3.2), which is local to the hart (§4.2.1); a guest asks for remote fences and IPIs through SBI (`riscv-sbi` Chapters 7 and 8) and starts virtual harts through HSM (Chapter 9), all of which reach the core, and SBI has remote `HFENCE.GVMA` calls for the core's own use (§8.4, §8.5).

**Firmware calls the core can intercept (*authority at boot*).**

- *Every guest firmware call is the core's.* Above: VS `ecall` cannot be delegated to the guest, and the core implements the SBI its guests see.
- *M-mode still decides.* Guest-page faults "may be delegated" by M-mode to HS only (§5.5.2); OpenSBI did, and the log reads its `medeleg` value as delegating bits 20, 21 and 23 ("realised machine"; bits 10 and 22 are set in the same value, *reasoning*). With `mstatus.TVM` 1, HS-mode access to `hgatp` traps to M-mode (§5.2.10), and PMP is "in effect regardless of virtualization mode" (§5.5). The H bit is bit 7 of `misa`, which implementations are encouraged not to hardwire (Chapter 5, introduction); *reasoning:* so firmware may be able to switch H off. Whether vendor firmware on the H-capable boards delegates as OpenSBI does was not checked: *unverified*.

**Second-stage translation, delivered interrupts and exits.**

- *Second-stage translation:* the G-stage, through `hgatp`, with modes Sv39x4, Sv48x4 and Sv57x4 (§5.2.10, §5.5.1). Measured here with Sv39x4 (mode 8) ("realised machine", "riscv64-b-opensbi"). H appears on the SpacemiT K3 and UltraRISC DP1000 ([goals-and-hardware §3.4](goals-and-hardware.md#34-riscv64)).
- *Virtualization-delivered interrupts.* Without AIA, the core injects them by writing `hvip` (§5.2.3). With AIA, an IMSIC can have guest interrupt files, one per `GEILEN` (`riscv-aia` §1.3.2, §3.1); `hstatus.VGEIN` selects which one the running guest sees, and to the guest it is indistinguishable from a real supervisor file (§6.1). A device's message-signalled interrupts can then reach a guest without the core, through an APLIC that forwards them or an IOMMU that translates MSI addresses (§6.1, §6.1.1, Chapter 8); a PLIC or APLIC itself "must be emulated for a virtual machine by the hypervisor" (§6.1). `GEILEN` may be zero (`riscv-isa-manual` Vol. II §5.2.4). Guest interrupt files are on the K3 only among the boards surveyed; QEMU's `virt` accepts `aia-guests` 0 to 7 ([goals-and-hardware §3.4](goals-and-hardware.md#34-riscv64)).
- *Exits* are traps to HS-mode, sorted by `scause` (§5.6.1). *Reasoning:* `htinst` may give a transformed copy of the trapping instruction (§5.2.9, §5.6.3), which spares the core reading guest memory to decode it; whether QEMU fills it was not checked.

**Option C on riscv64: the core as a guest.** If the core runs in VS-mode under another hypervisor, option A works as there (*reasoning*), but option B needs that hypervisor to emulate the H extension: "RISC-V nested virtualization requires an L0 hypervisor (running in hypervisor-mode) to trap-and-emulate the RISC-V H-extension" (`riscv-sbi` Chapter 15). The SBI nested acceleration extension lets the two share memory to batch CSR accesses and fences (same chapter, §15.1 to §15.4). There is no VHE-like variant: the H extension is "designed to be efficiently emulable" by an S-mode hypervisor trapping into M-mode (`riscv-isa-manual` Vol. II Chapter 5, introduction).

### What QEMU shows

QEMU 11.1.3 on the development Mac, TCG only, OpenSBI as firmware (`-bios default`), two runs with the same four checks. Both passed ([this note's log](../chunks/009-privilege-model/log.md) 2026-12-06).

- **Option A** (`-M virt -cpu rv64,h=false`): core in S-mode, `ecall` from U (cause 8), load page fault (13), supervisor timer taken from U. "riscv64-a-opensbi".
- **Option B** (`-M virt -cpu rv64,h=true`, feature `hext`): core in HS-mode, `ecall` from VS (10), load guest-page fault (21) with the address in `htval`, supervisor timer taken from VS. "riscv64-b-opensbi".
- **The realised machine** (devicetree and OpenSBI banner): base ISA `rv64imafdch` with `sstc`; the MMU allows Sv57, so Sv39 and Sv39x4 are available ("realised machine"). The default CPU has H on, so option A needs `h=false` (above).
- **Not run:** more than one hart, AIA guest interrupt files (`aia-guests`), `hvip` injection, delegation to the guest through `hedeleg` and `hideleg` (the spike sets both to 0), the guest's own `vstimecmp`, and nested virtualization.
