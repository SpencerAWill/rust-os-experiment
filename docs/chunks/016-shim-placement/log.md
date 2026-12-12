# 016 log: Where the shim sits, and which feature comes first

- **Status:** Living (2026-12-11)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-11 done claimed chunk 016 for #7 (research, M1, Order 50, unblocked, no other chunk in flight); branch chunk/7-shim-placement pushed
- 2026-12-11 decision maintainer asked to brainstorm and research first to align on what the chunk should produce, before any spec text is written
- 2026-12-11 surprise "shim" is a poor name: it is an interposition point inside the core (ADR 0004 §5), not a layer below it; the roadmap and open questions already say "interposition"; "shim" also collides with the compatibility adapters of the Later row
- 2026-12-11 decision scope (maintainer, following the recommendation): decide placement (a trait at the trap boundary inside the core; the forwarding variant kept as a later option) and the first feature (fault injection built on a crossing trace); settle only the ADR 0007 deferrals that decide whether the trace is complete (random numbers, when settings may change, multicore recording); the rest stay M5's with a stated default
- 2026-12-11 decision name: the ADR records the name decision (recommended: "interposition"); renaming existing documents is a separate chore after the ADR, because it touches accepted ADRs
- 2026-12-11 decision (my call) note goes in docs/research/interposition/ (README plus parts); the ADR is 0009
- 2026-12-11 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, docs/roadmap.md, reference/** -> docs-1, docs-3, docs-4, docs-5, docs-6, docs-7, interfaces-2, interfaces-5, specs-2, specs-4, specs-6, specs-7 (dispatched as the registered lessons-researcher agent)
- 2026-12-11 decision candidate features widened (maintainer asked for more): capability audit, resource-exhaustion and revocation injection, domain checkpoint and fork, schedule and time perturbation, message tap, call filtering, quotas, differential execution, fuzzing the core, information-flow tracking; added to spec §4.2 part C and §7. These come from general knowledge, unsourced until the note cites prior art
- 2026-12-11 decision the forwarding variant is the same mechanism a compatibility domain would use; ADR 0009 should say interposition and compatibility share it and differ in what they do (supports the rename)
- 2026-12-11 decision grill cold read (7 questions); main session's calls: fix the privilege-model citation (§7.3 is the note's, not ADR 0004's); criterion 2 accepts a per-crossing settings test; crate layout is #8's; placement is a hypothesis and a contradicting result stops and asks; the forwarding variant's missing events are a recorded limit, owner the chunk that adds forwarding. Open for the maintainer: may ADR 0009 add to ADR 0007's interface; then the first feature's scope (injection controls, trace sink); random numbers
- 2026-12-11 decision maintainer: ADR 0009 may add to ADR 0007's interface, additive only (F.8's probe), with one annotation line on ADR 0007; recorded in spec §2, §4.5, R9
- 2026-12-11 decision main session's calls (spec §4.4): injection is switched on by a holder of control through the domain's settings; faults chosen by a seeded schedule; injected faults recorded in the trace; the trace sink is a frame the controlling domain supplies, with the three interfaces-2 answers required in the ADR; random numbers decided by the note among hiding, an additive source and "not replayable"

- 2026-12-11 decision maintainer approved the spec; accepted

- 2026-12-11 done plan written: 6 researcher steps (parts A to G, E before D), then ADR 0009 and the ADR 0007 annotation, then the edits to existing documents; all of R1 to R10 covered; no extra lessons dispatch (the plan's paths are those of the spec)

- 2026-12-11 decision amendment approved by the maintainer after asking about other design considerations: spec §2, §4.2 (parts C, D, G), §4.4, §5 (R11 to R14), §7, §8, §9; plan steps 3, 5, 6, 7 updated. Added: M3 hook and settings-field reservation, observe versus change rights, composition rule and recorded settings writes, QEMU baseline; one-sentence items (trace format, sink exposure, observer effect, hardware trace assists) left to parts C, D and E

- 2026-12-11 done step 1 (researcher): wrote docs/research/interposition/README.md (index; parts B to G listed unlinked until written) and a-what-crosses.md (A.1 to A.6, R1 and R2), as of a91c815
- 2026-12-11 done sources for part A, read in reference/text with rg on 2026-12-11: intel-sdm 325462-093 Vol. 3A §2.5 (CR4.TSD, CR4.PCE, CR4.UMIP), §2.5.1, §2.8.9; Vol. 2B RDRAND, RDSEED and RDPID pages; Vol. 4 Tables 2-53, 2-56, 2-57 (MSR 140H bit 0); Vol. 1 §21.3 Table 21-70 (leaf 1FH x2APIC ID); amd-apm 4.11 Vol. 2 §3.2.10 (HWCR.CpuidUserDis), Vol. 3 CPUID and RDPRU pages; arm-arm DDI 0487 M.d §D24.10.15 (CNTKCTL_EL1), §D24.2.160 (RNDR accessor), §D24.2.83 (ID_AA64ISAR0_EL1 accessor), §D24.5.25 (PMUSERENR_EL0), §D24.2.174 (SCTLR_EL1.UCT), §B2.12.1, §B2.12.4; riscv-isa-manual 20261127 Vol. II §4.1.5, §3.1.11, §3.1.19, §3.3.2, §2.2.1 Table 93, Vol. I §5.2.1, §11.1.4.3
- 2026-12-11 done OpenSBI mseccfg and mcounteren: `gh api "repos/riscv-software-src/opensbi/commits?path=lib/sbi/sbi_hart.c&per_page=1"` printed `cf5eca3b61115e6d1d4c6bdc43fd810aa3f2a157 2026-11-24T10:00:24Z`; fetched raw.githubusercontent.com/riscv-software-src/opensbi/<that hash>/lib/sbi/sbi_hart.c (read, no code reused): in `mstatus_init`, a set of the S-mode seed bit of `mseccfg`, a clear of its U-mode seed bit (the field name, U followed by SEED, is not in `_typos.toml`, so it is described here) and `csr_write(CSR_MCOUNTEREN, -1);` (the last guarded by privileged spec version 1.10 or later). No web search was run for part A
- 2026-12-11 dead-end looked for OpenSBI's trap delegation (CSR_MEDELEG write) in sbi_hart.c at cf5eca3b61115e6d1d4c6bdc43fd810aa3f2a157: not in that file; which mode first takes a U-mode `seed` illegal-instruction left unverified in A.4
- 2026-12-11 done quotes in a-what-crosses.md checked verbatim (whitespace-normalised) against reference/text and goals-and-hardware/4c by a script in the session scratchpad: every quoted manual passage found; the misses were section and entry names, not quotes
- 2026-12-11 surprise two points the exokernel-interface note left unverified are answered: OpenSBI (at the commit above) sets mcounteren to all ones (J.3, G.3), and the aarch64 and riscv64 PMU controls are PMUSERENR_EL0 (fields reset UNKNOWN, so the core must clear them) and scounteren's HPM bits (J.5 question 5)
- 2026-12-11 surprise riscv64 differs from x86_64 and aarch64 on random numbers: OpenSBI clears the U-mode seed bit of mseccfg, so a U-mode `seed` access traps instead of reaching the entropy source; on x86_64 and aarch64 the core can only hide RDRAND or RNDR
- 2026-12-11 surprise x86_64 leaks the current core without a crossing: CPUID leaf 1FH returns the x2APIC ID (withdrawable only by optional CPUID faulting), and RDPID returns IA32_TSC_AUX with no privilege check (the core picks its value); relevant to part E (several cores) and S4
- 2026-12-11 decision spec R2 says "the settings of ADR 0007 J.3"; J.3 is the note's section and its one setting is counter readability (ADR 0007 decision 12); part A reads R2 that way and does not change the answer
- 2026-12-11 lesson? a "not checked" in an earlier note (OpenSBI's mcounteren) was settled in minutes by reading the firmware source at a pinned commit; firmware behaviour a note leaves unverified could be checked against the firmware source before it is deferred
- 2026-12-11 done verify step 1 (uncommitted, on a91c815): `typos docs/chunks/016-shim-placement docs/research/interposition` exit 0 after describing the mseccfg U-mode seed field instead of naming it (typos reads the name as a misspelling of "used"; allow-listing it in `_typos.toml` is the main session's call); `cargo xtask check-docs` reports one problem, "docs/research/README.md: `Contents` does not list `interposition/`", which plan step 8 fixes and step 1 may not touch; the A.3 table has 3 per-architecture rows (grep -c)
- 2026-12-11 lesson? check-docs fails as soon as a new research folder exists without a docs/research/README.md entry, so a plan that lists the note in step 8 leaves CI red from step 1; the index entry belongs in the step that creates the folder
- 2026-12-11 done step 1 (index and part A) checked: typos clean, check-docs 0 problems; research README entry moved up from step 8 (see plan Deviations)
- 2026-12-11 lesson? a new research folder's index entry in docs/research/README.md belongs in the step that creates the folder (check-docs fails otherwise)
- 2026-12-11 lesson? check a firmware point against its source at a pinned commit before deferring it (OpenSBI answered J.3/G.3)
- 2026-12-11 done step 2 (researcher): wrote docs/research/interposition/b-placement.md (B.1 to B.6, R3) and linked it in the index, as of 4339953 (uncommitted)
- 2026-12-11 done part B sources, fetched 2026-12-11 with curl into the session scratchpad (read, no code reused): NOVA hypervisor.org/eurosys2010.pdf (14 pages; §4 "approximately 9000 lines", §8.4, §8.5 3,900-cycle exit, 1,016 cycles transition, 600 cycles IPC "(15%)"); Fluke usenix.org legacy hibler.txt (§4.2, §4.3, §5.3, §6.2, §6.3 tracing nester 34% on readtest); rr arxiv.org/pdf/1705.05937 (v1; §3 "four context switches", §3.2 seccomp-bpf filter overhead "negligible"); Linux Documentation/trace/tracepoints.rst and Documentation/staging/static-keys.rst, pinned by `gh api "repos/torvalds/linux/commits?path=<file>&per_page=1"`, which printed `ac01fa73f5309a35eff83be61442a8891159b487 2025-05-14T15:19:32Z` and `6df140b2b156b0f7cda62ac93d50de7f8acd2d9b 2026-04-27T10:00:29Z`; the files fetched at those hashes were byte-identical (`cmp`) to master's
- 2026-12-11 done part B manual sections read in reference/text with grep/sed: intel-sdm 325462-093 Vol. 3C §27.6.3 (exception bitmap), §28.1.2, §28.1.3 (SYSCALL in neither list; RDRAND, RDSEED, RDTSC exiting); arm-arm DDI 0487 M.d §D1.4.9 rule RTNSNV (EL0 SVC to EL1 when HCR_EL2.TGE is 0); riscv-isa-manual 20261127 Vol. II §5.2.2 and Table 121 (hedeleg bit 8 writable). No web search was run for part B (sources were known from privilege-model §6 and exokernel-interface D)
- 2026-12-11 done quotes in b-placement.md checked verbatim (whitespace-normalised, curly quotes folded) by a script in the session scratchpad against the downloaded texts, reference/text, ADR 0004 and l-end-to-end.md: 23 of 23 found; two phrasings then reworded to avoid quoting a heading and joining two bullets
- 2026-12-11 decision part B supports the inside-the-core hypothesis; consistent with ADR 0004 decisions 3 and 5, no contradiction found, so no stop
- 2026-12-11 surprise a below-the-core shim does not see domain calls on x86_64 (SYSCALL causes no VM exit, SDM §28.1.2/§28.1.3) or aarch64 (EL0 SVC goes to EL1 with TGE 0), but on riscv64 an HS-mode shim can take every U-mode ecall by leaving hedeleg bit 8 clear
- 2026-12-11 surprise rr's own history is evidence against forwarding: ptrace's four context switches per call were its main cost, and it moved interception in-process with an in-kernel seccomp-bpf filter (rr §3, §3.2)
- 2026-12-11 lesson? a placement comparison should count what each option sees per architecture from the manuals (which traps reach which level), not only cost; "below" looked strictly more capable until the SYSCALL and SVC routing was checked
- 2026-12-11 done verify step 2 (uncommitted, on 4339953): `typos docs/chunks/016-shim-placement docs/research/interposition` exit 0; `cargo xtask check-docs` printed "check-docs: 0 problems"; b-placement.md 16,791 bytes; B.3 table has the three placements as columns
- 2026-12-11 done step 2 (part B) checked: typos clean, check-docs 0 problems, conclusion supports inside-the-core
- 2026-12-11 done step 3 (researcher): wrote docs/research/interposition/c-candidates.md (C.1 to C.7, R4 inputs and R14) and linked it in the index, as of 9394b4d188d94b99e418ac65bbbafd1a979ad9e8 (uncommitted)
- 2026-12-11 done part C sources, fetched 2026-12-11 with curl into the session scratchpad (read, no code reused): QEMU gitlab.com/qemu-project/qemu raw at tag v11.1.3 docs/system/replay.rst, docs/system/gdb.rst, docs/devel/tracing.rst, docs/devel/tcg-icount.rst; Linux Documentation/fault-injection/fault-injection.rst and Documentation/userspace-api/seccomp_filter.rst and syzkaller docs/syscall_descriptions.md, pinned by `gh api "repos/<owner>/<repo>/commits?path=<file>&per_page=1"`, which printed `fa79e55d467366a2c52c68a261a0d6ea5f8a6534 2025-07-24T14:31:46Z`, `9e9bd8f8ac02012176f9da75823c030e2c5f4bbc 2026-10-06T08:58:47Z` and `f550e092f20bedb5ac8afe072f6ec275d5136517 2025-07-18T10:10:40Z`, then fetched from raw.githubusercontent.com at those hashes; rr arxiv.org/pdf/1705.05937v1 (§8: "chaos mode", "Putting record-and-replay support in the kernel"); Theseus usenix.org osdi20-boos.pdf (§7.2: injection run atop QEMU). `grep -i overhead` over fault-injection.rst printed nothing; Theseus §7.2's text reports no injection overhead (its "Overhead" lines nearby are the heap bookkeeping section)
- 2026-12-11 done part C manual sections read in reference/text with grep/sed: intel-sdm 325462-093 Vol. 3C §36.1, §36.1.1, §36.2.5.1 (Intel PT, CPL and CR3 filtering), Vol. 1 §13.5.6 (PT state is XSAVE supervisor state component 8); arm-arm DDI 0487 M.d §A2.3 (FEAT_ETE, FEAT_TRBE "OPTIONAL from Armv9.0"); riscv-isa-manual 20261127 Vol. IV §2.1, §2.2, §2.6 (E-Trace 2.0.2; filtering informative, implementation specific)
- 2026-12-11 done part C AMD processor trace: `grep -c -i "processor trace" reference/text/amd-apm.txt` printed `0`
- 2026-12-11 done part C QEMU intel-pt: `qemu-system-x86_64 --version` printed `QEMU emulator version 11.1.3`; `qemu-system-x86_64 -accel tcg -M q35 -cpu max,+intel-pt -S -display none -monitor none -serial none -nodefaults` (killed after 3 s) printed `qemu-system-x86_64: warning: TCG doesn't support requested feature: CPUID[eax=07h,ecx=00h].EBX.intel-pt [bit 25]` (run at commit 9394b4d)
- 2026-12-11 done web search (WebSearch, standard) "QEMU TCG emulate Intel Processor Trace intel-pt CPU property": results were a qemu-devel thread (2024-01) and a gitlab issue (#2037) reporting the same TCG warning, and a commit limiting PT feature filtering to KVM; no QEMU documentation; not cited, replaced by the measurement above
- 2026-12-11 done quotes in c-candidates.md checked by a script in the session scratchpad against the downloaded texts, reference/text, shim-layer.md, goals-and-hardware and ADR 0003: all found except section names, log entry names and the measured QEMU line; one Intel PT quote was misquoted ("can be" for "to be") and fixed; PDF quotes from rr and Theseus checked against `pdftotext` output without layout
- 2026-12-11 surprise in-core revocation injection needs no new mechanism: a holder of an ancestor capability can really revoke at a chosen moment (E.6), and a forged revoked event would contradict the table the domain reads
- 2026-12-11 surprise the in-core message tap is weak: messages are guest data in shared frames and only notify crosses (H.2, H.3), so the core sees the doorbell, not the message
- 2026-12-11 surprise Intel PT is refused by QEMU TCG here and has no AMD counterpart in amd-apm; ETE/TRBE are OPTIONAL from Armv9.0; E-Trace privilege filtering is informative only, so hardware trace assists stay later candidates
- 2026-12-11 lesson? prior-art controls map onto a design's open choices: Linux fault injection's task filter and fail-nth are the per-domain setting and the deterministic schedule, seccomp's "highest precedent value" a composition rule; reading the prior art's control surface, not only its results, answers design questions
- 2026-12-11 done verify step 3 (uncommitted, on 9394b4d188d94b99e418ac65bbbafd1a979ad9e8): `typos docs/chunks/016-shim-placement docs/research/interposition` exit 0; `cargo xtask check-docs` printed "check-docs: 0 problems"; c-candidates.md 20,947 bytes; C.2 table has one row per main candidate (fault injection with two sub-rows, trace, record and replay, capability firewall, capability audit, checkpoint and fork, schedule and time perturbation, message tap)
- 2026-12-11 done step 3 (part C) checked: typos clean, check-docs 0 problems; the measured QEMU line now names its commit (specs-4)
- 2026-12-11 lesson? read prior art's controls, not only its results: Linux fault injection's task filter, fail-nth and seccomp precedence map to the per-domain setting, the seeded schedule and the composition rule
- 2026-12-11 done step 4 (researcher): wrote docs/research/interposition/e-completeness.md (E.1 to E.7, R5) and linked it in the index, as of a84fb2efa0e04455f0f84d36c37db8c62b5cbb4c (uncommitted)
- 2026-12-11 done part E sources, manual sections read in reference/text with grep/sed/awk: intel-sdm 325462-093 Vol. 2B RDRAND page (Description "available at all privilege levels"; #UD "If CPUID.01H:ECX.RDRAND[30] = 0"), Vol. 1 §7.3.17.1 (CF cleared when "returning no data transitorily"), Vol. 4 Table 2-52 (MSR 140H MSR_FEATURE_ENABLES bit 0, scope Thread); arm-arm DDI 0487 M.d §D24.2.160 (RNDR Purpose, NZCV 0b0100 on failure; EL0 accessor), §D24.2.83 (ID_AA64ISAR0_EL1 EL0: trap with FEAT_IDST, else UNDEFINED), §D24.2.137 (MPIDR_EL1 EL0: the same); riscv-isa-manual 20261127 Vol. II §3.1.19 (seed access control), §2.1 (CSR access without privilege raises illegal-instruction), §2.2.4 (mhartid 0xF14 MRO), Vol. I §11.1.4.1 (seed). No web search was run for part E
- 2026-12-11 done part E OpenSBI illegal instruction: `gh api "repos/riscv-software-src/opensbi/commits?per_page=1" --jq ...` printed `e5b92d32a4c27ffa608353134e29a30291128218 2026-12-11T12:04:43Z`; `gh api "search/code?q=CSR_MEDELEG+repo:riscv-software-src/opensbi"` listed lib/sbi/sbi_fwft.c, sbi_hsm.c, sbi_trap.c, sbi_hart.c and include/sbi/riscv_encoding.h; fetched with curl from raw.githubusercontent.com at e5b92d32a4c27ffa608353134e29a30291128218 lib/sbi/sbi_trap.c (469 lines), sbi_illegal_insn.c (175), sbi_emulate_csr.c (180), sbi_hart.c (882), read, no code reused: `delegate_traps` in sbi_trap.c writes `medeleg` with misaligned fetch, breakpoint and user ecall (plus page faults if the platform delegates them, and the H causes), not illegal instruction; sbi_trap.c dispatches CAUSE_ILLEGAL_INSTRUCTION to `sbi_illegal_insn_handler`, which sends the SYSTEM opcode to `system_opcode_insn`; `sbi_emulate_csr_read` has cases for htimedelta and the counter CSRs only, default `SBI_ENOTSUPP`, after which `truly_illegal_insn` calls `sbi_trap_redirect` with CAUSE_ILLEGAL_INSTRUCTION; in sbi_hart.c, CSR_MEDELEG is only printed. `cmp` of sbi_hart.c at cf5eca3b61115e6d1d4c6bdc43fd810aa3f2a157 and at e5b92d32a4c27ffa608353134e29a30291128218 printed nothing (identical). Run at commit a84fb2efa0e04455f0f84d36c37db8c62b5cbb4c
- 2026-12-11 done quotes in e-completeness.md checked by a script in the session scratchpad (whitespace-normalised, curly quotes folded) against reference/text (intel-sdm, arm-arm, riscv-isa-manual), ADR 0007, i-cores.md, g2-event-queue.md and goals-and-hardware/4c: all found except log entry names and one J.8 heading (found in j-devices.md); one phrase written in quotes that was not a quote was reworded
- 2026-12-11 surprise A.4's unverified point is settled: OpenSBI (at e5b92d32a4c27ffa608353134e29a30291128218) does not delegate illegal instruction, does not emulate `seed`, and redirects the exception to S-mode, so on riscv64 under OpenSBI every U-mode `seed` access is a crossing the trace sees
- 2026-12-11 surprise ADR 0007 fixes a per-domain counter setting "written by a holder of control" but its operations table has no operation that writes any setting, so in version 0 the setting can only keep its default; part E flags a settings-write operation as an additive item for ADR 0009 (interfaces-5)
- 2026-12-11 surprise RDRAND and RNDR can each fail without a crossing (CF=0 under load; NZCV 0b0100), so whether a draw succeeded is itself an input a recorder would need
- 2026-12-11 decision part E proposes: the trace claims crossing-completeness and states per run which inputs were withdrawn; settings writable at any time, applied per core at the next crossing, versioned by a generation every record carries; per-context order only across cores, with injection schedules counted per context; random-number hiding or a call, a total order and page-ownership tracking left to M5's record-and-replay chunk with version 0 as the default. No contradiction with the spec or ADRs 0004 and 0007 found, so no stop
- 2026-12-11 lesson? a "fixed now" setting in an accepted ADR can lack the operation that writes it; when a later chunk relies on a fixed mechanism, check the operations table for the writer as well as the field
- 2026-12-11 done verify step 4 (uncommitted, on a84fb2efa0e04455f0f84d36c37db8c62b5cbb4c): `typos docs/chunks/016-shim-placement docs/research/interposition` exit 0; `cargo xtask check-docs` printed "check-docs: 0 problems"; the E.5 table has three item rows (random numbers, settings at run time, several cores), each with decision, owner, default and what the trace cannot claim
- 2026-12-11 done step 4 (part E) checked: typos clean, check-docs 0 problems; additive items for step 7: settings-write operation (control), settings generation, trace record fields (core, per-context sequence, generation) and per-run withdrawn-input list
- 2026-12-11 lesson? a setting an accepted ADR fixes can lack the operation that writes it: check the operations table for the writer, not only the field
- 2026-12-11 done step 5 (researcher): wrote docs/research/interposition/d-first-feature.md (D.1 to D.12; R4, R9 inputs, R12, R13 inputs) and linked it in the index, as of 8398188a3ecdb90f9ac9d0aac4bc8fb1b2ffc189 (uncommitted)
- 2026-12-11 done part D sources: none new; ADR 0007 Decisions 6, 8, 9, 12, "Operations" (rights paragraph and table), "Event record and batch", Consequences; exokernel-interface C.1, C.2, C.3, C.5, C.6, F.4, F.7, F.8, G.3 (set event queue), G.6, G.7, I.2, J.5; parts A, B, C, E. No web search and no fetch was run for part D
- 2026-12-11 done quotes in d-first-feature.md checked by a script in the session scratchpad (whitespace-normalised, emphasis stripped) against docs/research, docs/adr and this chunk's documents: 20 of 20 found
- 2026-12-11 decision part D proposes: the first feature is a crossing trace with fault injection recorded in it (trace built first); no new domain right (control changes, a read copy of the sink frame observes; the domain kind has 4 of 5 rights, so room exists but is not spent); loss reported in the sink, not as an event (corrects spec §4.4's hypothesis); one sink per context; settings operation refuses self
- 2026-12-11 surprise spec §4.4's sink ("a frame the controlling domain supplies and holds a capability to") would, if the binding were recorded in the controller's slot, break ADR 0007 decision 9 (records about a domain in its own table); part D binds the sink like an event queue, through a copy in the traced domain's table, so the three interfaces-2 answers follow G.3's existing unbind rules. The main session may want a spec §4.4 amendment (specs-6)
- 2026-12-11 surprise the traced domain can delete its own sink slot and end its trace (any holder may delete, F.4); the design is tamper-evident (end record, delete recorded at entry), not tamper-proof
- 2026-12-11 surprise a write-only frame copy would not stop forging: read context writes a child's register block into any frame with write, so the lean is a copy with no rights; whether derive may produce an empty rights set is unstated in F.4 (unverified; M3's), fallback a read-only copy
- 2026-12-11 lesson? when a design adds a frame the core writes for a guest's observer, list every existing operation that writes guest-named frames (read context, batch, set event queue) before choosing the rights the observed party gets
- 2026-12-11 done verify step 5 (uncommitted, on 8398188a3ecdb90f9ac9d0aac4bc8fb1b2ffc189): `typos docs/chunks/016-shim-placement docs/research/interposition` exit 0; `cargo xtask check-docs` printed "check-docs: 0 problems"; d-first-feature.md 25,733 bytes (at the README's about-25 KB split guideline; trimmed from 27,712, not split); D.1 table has six candidate rows by five criteria
- 2026-12-11 done step 5 (part D) checked: typos clean, check-docs 0 problems; d-first-feature.md is about 25 KB (at the split point, trimmed not split)
- 2026-12-11 decision part D corrects spec 4.4 (a hypothesis section the spec said the note would confirm or correct): the sink binds through a rights-less copy in the traced domain's table, not the controller's slot (ADR 0007 decision 9); settings operation refuses self; loss is reported in the sink, not as an event. No spec amendment; ADR 0009 carries the corrected text; flagged to the maintainer at the review pause
- 2026-12-11 lesson? before choosing the rights an observed party gets on a frame the core writes, list every existing operation that writes a frame a guest names

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 0
security = 0
docs = 0
spec = 0
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 0
nit = 0

[findings.security]
blocker = 0
should_fix = 0
nit = 0

[findings.docs]
blocker = 0
should_fix = 0
nit = 0

[findings.spec]
blocker = 0
should_fix = 0
nit = 0

[findings.conditional]
blocker = 0
should_fix = 0
nit = 0

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 0
ids = []

[simplify]
files = 0
lines = 0
```
