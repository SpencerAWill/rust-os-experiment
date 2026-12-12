# E. Completeness of the trace

Status: Reference: not a decision. A part of [the interposition note](README.md).

The question: what can a trace of a domain's crossings claim to hold, given three items [ADR 0007](../../adr/0007-exokernel-interface.md) left to #7 and M5: random numbers, interposition settings that change while the domain runs, and a domain with several cores ([`j-devices.md`](../exokernel-interface/j-devices.md) J.5 questions 1, 2 and 6; J.8, "Left to #7 and M5")? For each, this part gives a proposed decision, or an owner and a default, and what the trace is left unable to claim. Part D chooses the first feature. No guest is required to be replayable (goals-and-hardware [*Interposition*](../goals-and-hardware/4c-failure-to-conflicts.md#interposition), "Decided for this project"), so the question is how far a trace can claim to be complete, not how to replay one.

Sources new to this part, each read on 2026-12-11 (log "part E sources"): OpenSBI's [`lib/sbi/sbi_trap.c`](https://github.com/riscv-software-src/opensbi/blob/e5b92d32a4c27ffa608353134e29a30291128218/lib/sbi/sbi_trap.c), [`lib/sbi/sbi_illegal_insn.c`](https://github.com/riscv-software-src/opensbi/blob/e5b92d32a4c27ffa608353134e29a30291128218/lib/sbi/sbi_illegal_insn.c) and [`lib/sbi/sbi_emulate_csr.c`](https://github.com/riscv-software-src/opensbi/blob/e5b92d32a4c27ffa608353134e29a30291128218/lib/sbi/sbi_emulate_csr.c) at commit `e5b92d32a4c27ffa608353134e29a30291128218` (the repository's head on 2026-12-11), read, no code reused; at that commit `sbi_hart.c` is byte-identical to the commit part A read (log "part E sources"). Manual sections are read in `reference/text/` and cited by document id, version and section, as in part A.

## E.1 Two claims a trace can make

*Reasoning,* from [`a-what-crosses.md`](a-what-crosses.md) A.1 and A.2:

- **Crossing-complete:** every crossing of the traced domain (each call as F.2's record with the core's copies, each event as one G.3 record, each withdrawn read as a fault) is in the trace, in the order it happened on its core. A hook at the trap boundary can make this claim for any domain, because every crossing passes it (A.1; [`b-placement.md`](b-placement.md) B.2).
- **Input-complete:** every input that reached the domain is in the trace, so a rerun given the trace sees the same inputs. This needs every row of A.2 withdrawn or recorded: time, random numbers, CPUID on x86_64, device frames, DMA, shared frames and cross-core order.

The first claim is the one the trace makes. The second holds only for a domain whose parent withdrew every input of A.2 that the core can withdraw, and only on an architecture where the rest can be withdrawn; E.2 to E.4 say where it fails. *Reasoning:* the trace should therefore say, for each run, which inputs were withdrawn, so that a reader can tell which of the two claims a given trace supports (E.6, item 3).

## E.2 Random numbers (J.5 question 1)

**What each architecture allows**, re-checked against the manuals:

| | What a user-level guest can run | Can the core withdraw it? | What the core can do instead |
|---|---|---|---|
| x86_64 | RDRAND and RDSEED: "This instruction is available at all privilege levels"; the only #UD conditions are a LOCK prefix and "If CPUID.01H:ECX.RDRAND[30] = 0" (`intel-sdm` 325462-093 Vol. 2B, RDRAND page; RDSEED alike, A.2) | No. *Reasoning:* the #UD condition names the processor's own CPUID bit, so a guest that is shown a hidden bit by an emulated CPUID still runs the instruction | Hide it, where CPUID faulting exists: MSR 140H bit 0 "Causes CPUID to #GP if CPL greater than 0 and not in SMM", scope Thread (MSR_FEATURE_ENABLES, `intel-sdm` Vol. 4 Table 2-53; Tables 2-56 and 2-57 list the MSR without describing the bit; A.2), or AMD's HWCR.CpuidUserDis (`amd-apm` 4.11 Vol. 2 §3.2.10); both optional (A.5) |
| aarch64 | RNDR and RNDRRS: at EL0 the accessor traps only "if IsFeatureImplemented(FEAT_RNG_TRAP) && SCR_EL3().TRNDR == '1'", to EL3; with FEAT_RNG it otherwise returns the value (`arm-arm` DDI 0487 M.d §D24.2.160, accessor pseudocode; RNDRRS alike, §D24.2.161) | No: the only trap is to EL3, which is firmware's (A.2) | Hide it: an EL0 read of ID_AA64ISAR0_EL1 traps to EL1 with FEAT_IDST (with HCR_EL2.TGE 0, as under ADR 0004's option A; the accessor calls `AArch64_SystemAccessTraptoEL1orEL2`) and is UNDEFINED without it (§D24.2.83, accessor pseudocode), so the guest learns the feature only from what the core tells it. Architectural argument (docs-6), as in A.5 |
| riscv64 | `seed` (Zkr): "access to the seed CSR in U-mode raises an illegal-instruction exception" unless M-mode set the U-mode seed bit of `mseccfg` (`riscv-isa-manual` 20261127 Vol. II §3.1.19); OpenSBI clears that bit on harts with Zkr (privileged version 1.12 or later) (A.2) | Yes, under OpenSBI: the access traps, and the trap reaches the core (below) | Deliver the trap as a fault (version 0's behaviour), or emulate the read from the core's own access, which OpenSBI grants by setting the S-mode bit (A.2) (*reasoning*) |

**riscv64: the trap reaches the core.** Part A left open which mode first takes a U-mode `seed` exception (A.4). At the commit above, OpenSBI's `delegate_traps` (in `sbi_trap.c`) writes to `medeleg` misaligned fetch, breakpoint and user `ecall`, plus the page faults and the software-check exception (`CAUSE_SW_CHECK_EXCP`) when the platform delegates them, and the hypervisor causes under H; illegal instruction is not among them, so the exception goes to M-mode. There `sbi_illegal_insn_handler` sends a CSR instruction to `sbi_emulate_csr_read`, whose cases are the counter CSRs and `htimedelta` (`sbi_emulate_csr.c`); `seed` falls to the default, `SBI_ENOTSUPP`, and the handler calls `truly_illegal_insn`, which passes the exception on through `sbi_trap_redirect` with cause illegal instruction (`sbi_illegal_insn.c`) (log "part E OpenSBI illegal instruction"). So a U-mode `seed` access reaches the core in S-mode as an illegal-instruction exception, which ADR 0007 delivers as a fault event ([`g2-event-queue.md`](../exokernel-interface/g2-event-queue.md) G.3): **on riscv64 under OpenSBI, every attempt to read hardware entropy reaches the core as a fault event, and the trace sees it.** *Reasoning:* this holds for OpenSBI at that commit; other firmware may set the U-mode bit, and the core cannot clear it from S-mode.

**Both instructions can also fail without a crossing.** RDRAND "returning no data transitorily" under load is signalled "by clearing the CF flag" (`intel-sdm` Vol. 1 §7.3.17.1), and RNDR that "cannot return a genuine random number in a reasonable period of time" sets PSTATE.NZCV to 0b0100 and returns 0 (`arm-arm` §D24.2.160, Purpose). *Reasoning:* even whether a read succeeded is an input, so a recorder would have to record the outcome, not only the value.

**Options** (goals-and-hardware *Interposition*, options B to D, and J.5 question 4):

- **Hide** where a manual allows it: CPUID faulting or CpuidUserDis on x86_64 where present, and the core's own answer to the ID-register trap on aarch64. A cooperating guest then does not use the instruction; "A guest that ignores the hidden bit still runs RDRAND or RNDR" (*Interposition*, option C, *reasoning*). Cost: on x86_64, an MSR write per switch for a domain with hiding on, since the control has scope Thread (Vol. 4; *Interposition*, "Cost per guest").
- **A core-supplied source**: a random-number call, or a page the core refills. Additive under F.8's probe either way (J.5 question 4). *Reasoning:* a call is a crossing, so its result is in the trace; reads of a page are not crossings, so a page would add another input A.2's list cannot see. If a source is added for tracing's sake, it is a call.
- **Declare it**: the trace states that random-number instructions were not withdrawn, and claims only crossing-completeness for that run.

**Proposed for ADR 0009** (*reasoning*):

- **Decision:** the trace claims crossing-completeness, never input-completeness, unless every input of A.2 the core can withdraw was withdrawn for the run; and each trace states which were (E.6, item 3). On x86_64 and aarch64 random-number instructions are always listed as not withdrawn, since neither manual lets a core at ring 0 or EL1 withdraw them; on riscv64 under OpenSBI a `seed` access is a fault event.
- **Owner:** the M5 chunk that builds record and replay (or, if none is scheduled, the first chunk that needs input-completeness). It decides between hiding and a random-number call.
- **Default until then:** version 0 as it stands: no random-number operation (ADR 0007, decision 12), no hiding setting, and on riscv64 a `seed` access delivered as a fault event, not emulated.
- **What the trace cannot claim:** on x86_64 and aarch64, that a guest drew no hardware random numbers between two crossings, nor what it drew or whether the draw succeeded; on riscv64, nothing about entropy beyond the fault records, and nothing under firmware that grants U-mode `seed` access.

This does not touch the first feature's first useful result: fault injection and a crossing trace need no random numbers (criterion 4 of part B's B.6 list, *reasoning*).

## E.3 Settings that change while the domain runs (J.5 question 2)

**What is fixed.** Interposition settings live in the domain and are written by a holder of **control** (J.5 question 2), and the counter setting is one of them, defaulting to readable (J.3). **What is missing.** ADR 0007's operations table has no operation that writes a domain's settings; set handler, set insert window and set event queue are the only setters, and none takes a setting ([ADR 0007](../../adr/0007-exokernel-interface.md), "Operations"). *Reasoning:* so in version 0 a domain's counter setting can only stay at its default; the write operation is an addition, flagged in E.6 (interfaces-5: the mechanism a part relies on is not in the defining table).

**What constrains the answer.**

- A domain runs on each core it holds time on, one context per core (ADR 0007, decision 2), so a write made on one core may find the domain running on others.
- "Stop of a context on another core has not necessarily taken effect when the call returns" ([`i-cores.md`](../exokernel-interface/i-cores.md) I.2 item 2), so a rule of writing only while stopped cannot be checked by the core at the moment of the write without waiting, and no call blocks except yield and wait (ADR 0007, decision 8).
- Settings take effect in two ways (*reasoning*, from A.2 and B.3): software settings (whether recording is on, the injection schedule) are read by the hook at each crossing; trap controls (CR4.TSD, CNTKCTL_EL1, `scounteren`, and CPUID faulting if adopted) are loaded into the core's registers when it enters the domain on that core.
- A domain never runs longer than its slice without a crossing: the core takes the CPU back at the end of a slice with its own timer (ADR 0007, decision 3), and that timer interrupt is a crossing (A.1).

**Options.** (a) Fixed at creation, as the forward-all flag is ([`f3-batching-and-validation.md`](../exokernel-interface/f3-batching-and-validation.md) F.8); (b) writable only while every context is stopped; (c) writable at any time, taking effect on each core at that core's next crossing for the domain.

**Proposed for ADR 0009** (*reasoning*):

- **Decision:** (c). A write by a holder of **control** may come at any time; it increments a **settings generation** held with the settings; on each core, the hook compares the generation it last applied for that context with the domain's at the domain's next crossing there (the one settings test per crossing that part B's bound already allows, B.3), and if they differ reloads the trap controls before returning to the domain. The write returns without waiting for other cores, as stop does (I.2 item 2). A parent that wants (b) gets it by stopping every context and polling **read context** until none is *running* (I.2 item 2), then writing; (a) is (c) with one write before the first resume. The write is itself recorded in the traced domain's trace, and each record carries the generation it was made under (E.6); where the write's record sits among the domain's own records is part D's composition rule.
- **Owner:** ADR 0009 for the rule; M3 for reserving the generation with the settings field (part G); M5 for the write operation's form.
- **Default:** a domain's settings are its creation defaults (counter readable, J.3; recording and injection off) until written.
- **What the trace cannot claim:** at which instruction a write took effect on a core where the domain was running; only that every record carrying the new generation was made under it, and that it took effect on each core no later than that core's next crossing for the domain, so within one slice (*reasoning*). Reads made between the write and that crossing under a setting that allowed them are not in the trace.

## E.4 Several cores (J.5 question 6)

**What the interface already says.** The interface does not promise "a total order of calls across cores" (ADR 0007, decision 11); "A recorder (S2) records per-core order and the cross-core order the core imposed, which only the core sees" (I.2 item 3, *reasoning*). Each event record carries a core index and a sequence number "per context, incremented for every record including dropped ones, so a gap shows loss" (G.3, record table), and a timestamp that is the raw counter (G.3). Timestamps from two cores compare only as far as counters agree: riscv64 requires harts' real-time clocks "synchronized to within one tick", aarch64 a "uniform view of system time", and on x86_64 agreement between processors is *unverified* (I.2 item 4).

**What the trace cannot see between cores**, from A.2: the order of stores between cores, the outcome of a load-exclusive and store-exclusive pair (`arm-arm` §B2.12.1, §B2.12.4) or of LR and SC (`riscv-isa-manual` Vol. II §3.3.2; Vol. I §5.2.1), each *reasoning* as in A.2.

**Which core a domain is on**, checked per architecture (docs-7):

- *x86_64.* Readable without a crossing: CPUID leaf 1FH's x2APIC ID unless CPUID faults, and IA32_TSC_AUX through RDPID and RDTSCP (A.2, A.4). *Reasoning:* the core chooses IA32_TSC_AUX, so it can write the core index, which the trace already records; the x2APIC ID is an input the trace does not hold unless CPUID faulting is on.
- *aarch64.* MPIDR_EL1 at EL0 traps to EL1 with FEAT_IDST and is UNDEFINED without it (`arm-arm` §D24.2.137, accessor pseudocode), so the physical core is not readable without a crossing. TPIDRRO_EL0 is readable at EL0, but it holds what a register block loaded through the core put there, not a core number the hardware supplies ([ADR 0007](../../adr/0007-exokernel-interface.md), "Entry per architecture").
- *riscv64.* `mhartid` is a machine-level read-only CSR (`riscv-isa-manual` Vol. II §2.2.4, "MRO"), and "Attempts to access a CSR address without sufficient privilege raise illegal-instruction exceptions" (Vol. II §2.1), so U-mode cannot read it without a trap.

**Options** (goals-and-hardware *Interposition*, E and F; J.5 question 6):

- **Per-core order only:** the trace holds each context's crossings in order, tagged with core index and sequence number, and claims nothing across cores beyond what timestamps give where counters agree.
- **A total order of recorded crossings:** one sequence number per trace, taken atomically at each recorded crossing. *Reasoning:* it costs a shared cache line per crossing of a traced domain on several cores, nothing for other domains; it orders crossings, not the memory accesses between them.
- **One core at a time (E):** a grant pattern, time on one core only (J.5 question 6; [`b-resources.md`](../exokernel-interface/b-resources.md) B.4); the parent chooses it and no interface item is needed.
- **Page-ownership tracking (F):** the core changes a recorded domain's mappings to order sharing, possible because guests never write page tables (J.5 question 6); SMP-ReVirt measured up to 8.7 times slower on two CPUs (*Interposition*, "Cost per guest").

**Proposed for ADR 0009** (*reasoning*):

- **Decision:** the first trace records per-context order: each record names its core index and a sequence number per context (as event records already do, G.3), and the settings generation (E.3). It makes no claim of order across cores. A parent that needs one total order runs the traced domain on one core (option E). A fault-injection schedule that counts crossings (the *n*th call) counts per context, since only per-context order repeats across runs; part D takes this into the schedule's form.
- **Owner:** the M5 chunk that builds record and replay, for a total order of recorded crossings and for option F.
- **Default:** per-context order; a domain traced on several cores is traced, not refused.
- **What the trace cannot claim:** the order of two crossings on different cores (except, on aarch64 and riscv64, where their timestamps differ by more than the counters' disagreement), the order of memory accesses between cores, exclusive-pair and LR/SC outcomes, and, on x86_64 without CPUID faulting, which physical core the guest believed it was on.

## E.5 The three items in one table

| Item | Proposed decision | Owner of what is left | Default | What the trace cannot claim |
|---|---|---|---|---|
| Random numbers (J.5 question 1) | The trace claims crossing-completeness and states which inputs were withdrawn; random-number instructions are listed as not withdrawn on x86_64 and aarch64 (E.2) | M5's record-and-replay chunk: hiding against a random-number call | Version 0: no random-number operation, no hiding; on riscv64 under OpenSBI a `seed` access is a fault event | On x86_64 and aarch64, whether and what a guest drew between crossings; on riscv64, anything under firmware that allows U-mode `seed` |
| Settings changing at run time (J.5 question 2) | Writable at any time by a holder of **control**; a settings generation; each core applies a write at the domain's next crossing there; the write is recorded and each record carries its generation (E.3) | M3 reserves the generation with the settings field; M5 gives the write operation its form | Creation defaults until written: counter readable, recording and injection off | The instruction at which a write took effect on a running core; reads allowed by the old setting between the write and that crossing |
| Several cores (J.5 question 6) | Per-context order with core index and sequence number; no cross-core order claimed; one core at a time for a total order; injection schedules count per context (E.4) | M5's record-and-replay chunk: a total order of recorded crossings, page-ownership tracking | Per-context order; multicore domains traced | Cross-core order of crossings and of memory accesses, exclusive and LR/SC outcomes, the x2APIC ID on x86_64 without CPUID faulting |

## E.6 Items for ADR 0009's additions table

Each must pass F.8's probe in part D or ADR 0009; listed here because this part relies on them (*reasoning*):

1. **An operation that writes a domain's interposition settings**, needing the domain with **control**. Extends ADR 0007's operations table (F.4) and decision 12; additive, a new operation number found by probe (F.8). Without it, J.3's counter setting cannot be changed from its default.
2. **A settings generation** in the settings layout, incremented by each write (E.3). Part of the settings field M3 reserves (part G); extends J.5 question 2.
3. **In the trace format** (new, not in ADR 0007): per record, the core index, the per-context sequence number and the settings generation; per run, which inputs of A.2 were withdrawn (counter setting, CPUID hiding where adopted, architecture and, on riscv64, whether `seed` traps). Part D owns the format and its versioning.

Not added (defaults above): a random-number call or page, a hiding setting, and a total-order sequence number, each left to M5's record-and-replay chunk.

## E.7 Part E in one sentence each

- **Claim:** the trace is crossing-complete; it is input-complete only for a run that withdrew every withdrawable input, and it says which were withdrawn (E.1).
- **Random numbers:** not withdrawable on x86_64 or aarch64 from ring 0 or EL1, only hidden; on riscv64 under OpenSBI a U-mode `seed` access is a fault event (illegal instruction), so the trace sees it (E.2).
- **Settings:** writable at any time, applied per core at the next crossing, versioned by a generation every record carries; version 0 has no operation that writes them, which ADR 0009 adds (E.3, E.6).
- **Several cores:** per-context order only; a total order needs one core at a time or a later addition (E.4).
- **Answer to an earlier unverified point:** A.4's question of which mode first takes a U-mode `seed` exception: M-mode, which passes it to S-mode under OpenSBI at the commit above (E.2).
