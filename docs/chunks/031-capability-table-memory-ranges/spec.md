# 031: Capability table with memory-range capabilities

- **Status:** Accepted (2026-12-23); amended 2026-12-23 (address right: §4.6, R4, R7, R17, §6, §8; approved by the maintainer)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** #93 (done, PR #185: ADR 0012) · **Decides:** no ADR (one annotation on ADR 0012, §4.9)
- **Issue:** #182, the chunk issue (the pull request closes it)
- **Estimated size:** about 600 changed lines, excluding tests, lockfiles and generated files (`kernel` table about 350, `abi` about 100, boot demo about 80, the boot marker in `xtask` about 40, the Kani harness about 30)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

"Mine" marks a decision the maintainer has not made; the grill takes each one. Decisions the maintainer made on 2026-12-23: no lock in this chunk (§4.9); a reference of a 32-bit index and a 32-bit generation in a `u64` (§4.2); derive of a memory range is a carve only, a departure from the issue's "copy or carve" (§4.6); derive may produce an empty rights set (§4.6); the ADR 0012 change is an annotation, read at this approval (§4.9).

## 1. Summary

This chunk adds the first slice of the core's capability table ([ADR 0007](../../adr/0007-exokernel-interface.md) decisions 4 and 5): one flat table of slots the caller supplies, with one kind (a memory range), and three operations on it, derive (a carve), inspect and delete. It is safe code in `kernel`, the status codes it returns are the first contents of `abi`, a reference model checks it, and `kmain` runs a few operations at boot on all three architectures. It comes now because every later M3 piece (revoke, the boot memory map as the initial domain's ranges, retype, page tables, create domain) needs the table, and the interface is cheapest to correct while `abi` is at major version 0 and nothing depends on it.

## 2. Goals and non-goals

Goals:

- A table whose references carry a generation, so a reference to an emptied or reused slot is refused, and a generation that would wrap retires its slot instead.
- Derive of a memory range with rights that only shrink, inspect, and delete of a capability with no children, each with every refusal tested.
- A reference model of the derivation tree compared with the table over every short sequence of operations, and a broken variant of the table that the comparison rejects.
- The boot prints the operations' results on x86_64, aarch64 and riscv64, and `cargo xtask run --arch <arch>` fails if one is wrong.
- Kani tried on the table's host logic ([ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md) decision 8).

Non-goals:

- **Locks, and anything about more than one core.** The table's operations take `&mut self`. The obligations of [ADR 0012](../../adr/0012-capability-table-serialisation.md) Decision 5 move to the chunk that adds the lock (§4.9). A build-time bound on the number of cores is that chunk's decision (a constant, as there is no allocator); it is not made here.
- Revoke, retype, create domain, domains, mapping, events, and any kind but the memory range. Delete refuses a capability with children (*has children*), so a delete never has to re-attach children.
- A call path: no system call, no operation numbers, no interface version, no probe operation (ADR 0007 decision 8 fixes the last two forever, so this chunk assigns neither).
- The initial domain's memory ranges from the boot memory map (a later M3 chunk). The boot demo builds its table from constants.
- Speculation hardening itself: the lookup is written so it can be added at one place (§4.5).
- Insert windows and a destination other than the caller's own table: there is one table.

## 3. Guide-level explanation

A table is made over a slice of slots the caller owns. The boot code inserts one root capability (a range of memory and its rights), derives a smaller range from it into an empty slot it names, reads it back with inspect, deletes it, and sees the delete of the root refused while a child exists:

```rust
let mut slots = [Slot::EMPTY; 4];
let mut table = Table::new(&mut slots)?;
let root = table.insert_root(0, 0x1000, 0x1000, Rights::ALL)?;
let child = table.derive(root, 1, 0x400, 0x400, Rights::READ)?;
assert_eq!(table.inspect(child)?.length, 0x400);
assert_eq!(table.inspect(child)?.base, None); // no address right: the base stays hidden
assert_eq!(table.delete(root), Err(Error::HasChildren));
table.delete(child)?;
assert_eq!(table.derive(root, 1, 0x400, 0x400, Rights::READ).map(|r| r.generation()), Ok(2));
assert_eq!(table.inspect(child), Err(Error::StaleReference));
# Ok::<(), Error>(())
```

## 4. Reference-level design

### 4.1 Crates

- `abi` (`forbid(unsafe_code)`): `Error` and `CapRef` (§4.2, §4.3). Mine: the reference's encoding is in `abi` because a guest will build the word.
- `kernel` (`forbid(unsafe_code)`): module `cap` with `Table`, `Slot`, `Rights` (`Rights::ALL`, `READ`, `WRITE`, `EXECUTE`, `DERIVE`, `ADDRESS`, `EMPTY`), `Info`. `Info`, `Rights`, `CapRef` and `Error` derive `Clone`, `Copy`, `Debug`, `PartialEq` and `Eq`; `Error` also implements `Display` and `core::error::Error`; `Slot` is `Clone` and `Copy`, opaque (no public fields). Operations return `Result<_, Error>` and a result is never ignored (`#[must_use]` comes with `Result`). *(Main session's call, from the API-guideline check; the declared signatures and the §3 example were compiled in a stub crate.)* No allocation, no `std` outside tests, no new dependency.
- `kernel-image`: `kmain` calls a function of `kernel` that runs the demo (§4.8) and writes through the console it already has.

### 4.2 The reference

A `CapRef` is a `u64`: the slot index in bits 0 to 31, the generation in bits 32 to 63 (decided by the maintainer). The generation of a live slot is in 1 to `u32::MAX`. The word 0 is never a valid reference, and the word `u64::MAX` is reserved for **self** (ADR 0007 decision 5; wait's "absent when the reference is 0"). `CapRef::new(index, generation)` is `None` for generation 0 and for the word `u64::MAX` (self); `CapRef::index`, `generation` and `from_raw`/`raw` are total. The table refuses `u64::MAX` as *bad reference* (a domain capability for **self** does not exist yet).

A slot's generation is raised by one when its capability is deleted. A slot whose generation is `u32::MAX` when its capability is deleted is **retired**: it is never used again, and a reference to it is *stale*. Mine: retirement, not wrap, is the rule the issue asks to be decided; it loses one slot per 2^32 − 1 reuses of that slot.

### 4.3 Status codes (in `abi`)

`Error` is `#[repr(u64)]`, the refusals only: the wire status 0 is the constant `abi::OK`, and `Error`'s values start at 1, so `Err(Error::Ok)` cannot be written. `Error` has `TryFrom<u64>` (0 and every unassigned number fail), the decoding side (lesson interfaces-6: the core writes it, a guest reads it). *(Main session's call, from the cold read.)* Mine: the values are version 0 and may change before major version 1; they are numbered from 1 in this order: `BadReference`, `StaleReference`, (3 left free for `WrongKind`, assigned with a second kind), `MissingRight`, `InvalidArgument`, `RightsExceedSource`, `OutsideSource`, `SlotOccupied`, `TooDeep`, `HasChildren`, and `Retry`, assigned and never returned (ADR 0007 decision 11 reserves the result now). Mine: a carve that overlaps an earlier carve returns `OutsideSource`, since the range is outside the source's unused part; no separate code.

### 4.4 The slot and the table

A `Slot` is empty (holding the generation its next capability will have), retired, or full. A full slot holds: the kind (only memory range), base and length (`u64`), rights (`u8`), the generation, the **parent** index, the **first child**, the **previous** and **next sibling** indices (`u32`, a reserved value for none), the **depth** (`u8`; a root is 0), and `carved`, the sum of the lengths of its children's ranges (the unused space of a range is its length minus `carved`). Mine: a doubly linked child list makes delete constant-work (a singly linked list would need the predecessor). The slot's parent index is readable (ADR 0009 "Constraints on M3 and M5") and `Slot` has room for a later per-slot record: its size and layout are not frozen; a test asserts only the size cap of 031-R16.

`Table::new(&mut [Slot])` fills the slice with empty slots of generation 1 and fails with `InvalidArgument` if the slice has `u32::MAX` slots or more (an index must not collide with the none value). The links (parent, child, sibling) are indices into this one table, and `Info`'s parent field is a slot index of this table: both are single-table only and not promised. Derive into another domain's table (ADR 0007 decision 5) puts a child's parent in a different table, and will change the link format and that field (a table plus an index), without telling the child where its capability sits in the parent's table. Reusing a table's memory for a new `Table` must not revive earlier references (`Table::new` resets every generation to 1): an obligation of the chunk that destroys domains. *(Security review.)* `Table` borrows the slice; the caller (later, the creator's memory range) owns it.

### 4.5 Lookup

One private function turns a `CapRef` into a full slot index and is the only code that does so. It returns `BadReference` for `u64::MAX`, a word with generation 0 (the word 0 included) and an index past the table, `StaleReference` for an empty or retired slot or a generation that differs, and the index otherwise. Every guest-supplied index (a reference's, and the destination slot of `derive` and `insert_root`) goes through one private bounds-check function that this lookup uses too; speculation hardening (an index mask) is added there, and only there. *(Security review, 2026-12-23.)* Mine: an empty slot is reported as *stale*, not *bad*, since a reference to a slot that was filled and emptied is the case the generation exists for; *bad reference* is only for a word that never could name a slot (generation 0, `u64::MAX`, an index past the table).

### 4.6 Operations

- **`insert_root(slot, base, length, rights)`**: for the boot code that builds the initial domain, not an operation a guest can call; it is `pub(crate)` or a boot-only builder, never reachable from a call path (it creates authority from nothing). Its overlap scan covers live roots only, so a deleted root's range can be added again by boot code; the memory-map chunk MUST also keep kernel image, stack and table memory out of every root. *(Security review.)* Fills an empty slot with a capability with no parent. Refuses `InvalidArgument` for a zero length, a range that wraps the address space, rights outside the five defined below, a slot index past the table, or a range that overlaps another root's (it scans the table: boot code only; so no two roots hold the same memory, ADR 0007 C.3); `SlotOccupied` for a full or retired slot. Returns the new reference. *(Main session's call: the overlap check, since the next M3 chunk feeds the boot memory map through this call.)* A root MAY be deleted when it has no children: its range then belongs to no capability until boot code adds it again, which is intended (a domain giving up memory it has not lent); the delete does not return it anywhere. *(Main session's call, lesson interfaces-2.)*
- **`derive(source, dest_slot, offset, length, rights)`**: a carve (§4.7). *(Amendment of 2026-12-23, security review, decided by the maintainer: the range is named by an `offset` from the start of the source's range, not by an absolute base, so a holder of a range without **address** never needs, and cannot learn, its physical base. The child's stored base is the source's base plus `offset`, computed with `checked_add`.)* Refuses in this order: the reference (§4.5); `MissingRight` if the source lacks **derive**; `InvalidArgument` for a zero length, a wrapping range, rights outside the defined five or a destination index past the table; `RightsExceedSource` if the rights are not a subset of the source's; `OutsideSource` if `offset + length` (checked; a wrap is `InvalidArgument`, as before) is past the source's length or the range overlaps a child's; `SlotOccupied` if the destination is full or retired; `TooDeep` if the source's depth is `MAX_DEPTH` or more. Nothing changes on a refusal. On success: the destination holds the capability with depth one more than the source's, the source's `carved` rises by the length, the child is linked as the source's first child, and the new reference is returned. Mine: `MAX_DEPTH` is 8 (the spike's was 4); the value is revisited with revoke, whose walk it bounds. Decided by the maintainer: derive of a memory range is always a carve; a copy of a memory range does not exist, since ADR 0007 C.3 makes memory ranges "carved, never copied" so that no two holders can use the same kernel memory. The issue's "a copy, or a carve" is read as: a carve of the whole of a range's unused space is the nearest thing, and a copy comes with the kinds that have one (frames, device frames, interrupt sources).
- **`inspect(cap)`**: the reference (§4.5), then an `Info` of kind, base (an `Option<u64>`: `Some` only if the rights contain **address**, else `None`; *amendment of 2026-12-23*), length, rights, `carved`, parent slot index (`Option<u32>`, `None` for a root; an index, not a `CapRef`, so inspect never hands out a working reference) and depth. Mine: it returns these as a Rust struct for now; the packed word of ADR 0007's inspect (kind 0 to 7, rights 8 to 15, size 16 to 62) belongs to the call path.
- **`delete(cap)`**: the reference (§4.5); `HasChildren` if the capability has a child. Otherwise it unlinks the slot from its parent's child list (constant work), lowers the parent's `carved` by its length, and empties the slot with its generation raised by one, or retires it (§4.2). Work is a fixed number of slot accesses.

Rights are `Rights(u8)` with five defined bits: **read**, **write**, **execute**, **derive**, **address** (a memory range has all five, ADR 0007 "Rights"). A set bit outside these is `InvalidArgument`. Decided by the maintainer: derive MAY produce an empty rights set. ADR 0009 prefers a no-rights copy for the trace sink; a capability with none can only be inspected and deleted, since derive needs **derive**.

### 4.7 Carving and unused space

The unused space of a range is not kept as a list: it is the range minus the ranges of its children, which the child list holds. A carve names its range, and `derive` checks it against each child of the source: work is at most the number of the source's children, so at most the table's slot count less one. Mine: this bound, the table's size, is "the fixed bound" of a derive for this chunk, with no cap on the children of one range (a guest-sized table makes it guest-sized work; under ADR 0012's one lock it would stall other cores, so the lock chunk MUST cap children per range or table size, ADR 0007's table-size cap, or use a structure that is not a linear scan; the annotation of §4.9 records this) *(security review, decided by the maintainer: annotation, not `MAX_CHILDREN` now)*; delete, which ADR 0007 asks to have a fixed bound, is constant. `carved` makes the sum available without a walk, and the model check compares it with the sum over the children.

### 4.8 Boot demo

`kernel::cap::boot_demo(out: &mut dyn Write) -> fmt::Result` builds a table of 8 slots on the stack (about 400 bytes at about 48 bytes a slot, well inside the 16 KiB boot stack with no guard page; R16 caps it at 1 KiB), runs fixed operations, and writes one line per result: `cap: <operation> -> <status or value>`, then `cap: all checks passed` only if every result is the expected one, else `cap: FAIL <step>`. `kmain` calls it after the banner and, with `boot-panic`, before the panic. The `xtask` boot marker (`marker` in `xtask/src/image.rs`) becomes the `cap: all checks passed` line, so a wrong result, a hang and a missing call all fail the run on the deadline. Mine: the banner's `image at <addr>` check, which `image.rs` ties to the banner format, stays as a second required line (`run` requires both).

### 4.9 Locks and ADR 0012

The table has none. ADR 0012's Consequences says the first M3 chunk, #182, "must give the lock starvation-freedom, test it, and meet the obligations of Decision 5", and the issue says this chunk adds no lock. The maintainer decided the issue holds (2026-12-23). This chunk adds an annotation to ADR 0012 (dated, as ADR 0007's are) saying that sentence and the obligations of Decision 5 pass to the chunk that adds the lock and a second core, and that the flat table of this chunk has no per-slot or per-table lock, so ADR 0012 structure A applies to it unchanged. It names every place ADR 0012 assigns work to #182: the summary paragraph, Decision 2's heading and its "must use a starvation-free lock … and test it", Decision 5's heading, and the Consequences sentence, so none is left saying #182. It also records the derive-scan obligation of §4.7 for the lock chunk. It changes no decision: the lock is still one lock over all tables and still starvation-free; only the chunk that owes it changes. *(Decided by the maintainer: an annotation, read at the spec approval.)*

### 4.10 Reference model and Kani

**Model.** A test-only model keeps the derivation tree as plain data (`std`, a vector of nodes with explicit parent and child sets, a free list). A test searches breadth first from `Table::new` plus an `insert_root` of the 4-unit root (an empty table refuses every operation, so the search would check nothing) (derive over each source, destination slot, and a small set of ranges and rights; delete over each reference, including stale ones) over a table of 4 slots and a root of 4 units, skips a state already seen (a test-only `Hash` and `Eq` on `Slot`), and after each step compares the table with the model: each operation's result, the set of live references and, for each, its range, rights, parent, depth and `carved`. Mine: the claim is **every state reachable in at most *n* operations**, not every sequence (the sequences number about 10^16 at *n* = 6); *n* = 6 if the number of states and the run time allow, else less, and the plan records both, with the number of states per depth. The table has a private test-only fault switch with at least these variants, each of which the comparison MUST reject: delete skips the children check; derive skips the overlap check; derive skips the rights subset check; delete does not raise the generation; the lookup ignores the generation; delete does not lower `carved`; derive ignores the missing **derive** right; derive skips the inside-the-source check; derive stores a child without **address** one unit off its base (found in review: `inspect` hides that base, so the model also compares the stored base) *(ninth variant, added in stage 5)*. The depth limit (`TooDeep`, unreachable with 4 slots) and retirement are covered by unit tests only, not the model. Mine: P1 to P6 of the spike are not repeated (revoke, kernel memory, domains); the model's properties here are named M1 to M6 in the plan.

**Kani.** A harness (`#[cfg(kani)]`) over the table's derive and delete for a table of 3 slots, for up to 3 operations with symbolic arguments, from `Table::new` plus an `insert_root` of a symbolic root (without it every operation is refused and the invariants hold trivially), with `kani::cover!` showing that a derive and a delete each succeed in some run (a bounded run, not an induction from an arbitrary state, which would need a constructor of arbitrary states), checking with the invariant function of R10 (`Table::check`, compiled under `cfg(any(test, kani))`, used by the model test too); the result claims no more than that bound. Kani 0.68.0 is installed on the maintainer's machine. If it cannot run on the table, the log records why. Kani is not part of `cargo xtask ci`; Mine: no CI job for it in this chunk (a tool step later, ADR 0006 consequences), and a `cfg(kani)` entry in the lint table's `check-cfg` so `unexpected_cfgs` does not fail.

## 5. Requirements

- **031-R1** A `CapRef` MUST be a `u64` with the index in bits 0 to 31 and the generation in bits 32 to 63; the word 0 MUST never be a valid reference and `u64::MAX` MUST be reserved for self.
- **031-R2** The table MUST refuse a reference whose slot is empty, retired or of another generation with `StaleReference`, and a word that cannot name a slot with `BadReference`, in one lookup function; and every guest-supplied slot index, the destination of `derive` and `insert_root` included, MUST be bounds-checked by the one private function that lookup uses; generation 0 and the word 0 are `BadReference`.
- **031-R3** Deleting a capability MUST raise its slot's generation by one, so every earlier reference to the slot is refused; a slot whose generation is `u32::MAX` MUST be retired and never refilled.
- **031-R4** `derive` MUST name the child's range by an offset into the source's range, and MUST make a child whose rights are a subset of its source's and whose range lies inside the source's range and overlaps no other child; otherwise it MUST refuse with the status of §4.6 and change nothing.
- **031-R5** `derive` MUST refuse a source without **derive** with `MissingRight`, and a source at `MAX_DEPTH` or deeper with `TooDeep`.
- **031-R6** `delete` MUST refuse a capability that has a child with `HasChildren`, and otherwise MUST return its range to its parent's unused space.
- **031-R7** `inspect` MUST return the kind, range (its base only when the rights contain **address**), rights, carved amount, parent and depth of a live capability, and a refusal for any other reference.
- **031-R8** `derive` MAY produce an empty rights set. Rights bits outside the five defined MUST be refused with `InvalidArgument`.
- **031-R9** Every operation MUST do a bounded amount of work: `delete` and `inspect` a fixed number of slot accesses, `derive` at most the source's number of children plus a fixed number.
- **031-R10** After any operation, from any reachable state: each full slot's `carved` equals the sum of its children's lengths and is at most its length; children's ranges are inside the parent's and disjoint; each child's rights are a subset of its parent's and its depth is the parent's plus one; the child lists of the parent links agree both ways; and no empty slot is linked.
- **031-R11** The reference-model comparison MUST pass, and each of its broken variants (§4.10, nine) MUST be rejected, and the model and the Kani harness MUST start from a table with a root.
- **031-R12** `abi` MUST hold `Error` and `CapRef` and nothing that assigns an interface version, a probe operation or an operation number.
- **031-R13** `cargo xtask run --arch <arch>` MUST exit non-zero on x86_64, aarch64 and riscv64 when any boot-demo result is not the expected one, and zero only when `cap: all checks passed` was printed and the banner's line is in the same log (the run waits for the `cap:` line, then checks the banner; a missing demo fails on the deadline, and `cap: FAIL` may end it early). The `--panic` run keeps its own marker (`: deliberate`) and does not require the `cap:` line, though the demo runs before the panic and its lines appear in the log. *(Main session's call.)*
- **031-R14** The code MUST be safe: no `unsafe` in `abi` or `kernel`; `kernel-image` gains none.
- **031-R15** The seL4 error table for Untyped (`Retype`) and CNode (`Delete`, `Revoke`, `Copy`) MUST be compared with §4.3 and §4.6, and each refusal seL4 has that this design drops MUST be listed in the log and, if it matters, in a follow-up issue (lesson interfaces-5).
- **031-R16** The boot demo's 8 slots MUST fit the 16 KiB boot stack with room to spare: a host test MUST assert `8 * size_of::<Slot>()` is at most 1 KiB (mine: the cap).
- **031-R17** *(amendment of 2026-12-23)* No operation's result, including the order of its refusals, MAY depend on the physical base of a range whose rights lack **address**, for a caller holding only such ranges: `inspect` returns `base: None` for it, and `derive` takes offsets. `insert_root` (boot only) still takes an absolute base.

## 6. Cross-cutting concerns

- **`unsafe`:** none in `abi` or `kernel` (`forbid`). `kernel-image` calls a safe function; its existing allowed module is untouched.
- **Privilege and trust boundaries:** every reference and every range will come from a guest; the table treats them as untrusted: all arithmetic on ranges is checked (`checked_add`), indices are bounds-checked in the lookup, and no operation reads outside the supplied slice. The boot code is the only caller of `insert_root`.
- **Architecture portability:** `abi` and `kernel` are the same on all three; `kernel-image` calls the demo from its shared `kmain`. Nothing here depends on an architecture except the 16 KiB boot stack below.
- **Concurrency and memory ordering:** none: `&mut self`, one core. ADR 0012's lock, its starvation-freedom, lock order, interrupt masking and the rule against waiting for another core while locked are the next chunk's (§4.9).
- **Interfaces and ABI:** the reference layout and the status codes are the first `abi` contents and are not frozen (major version 0, no consumer). Lesson interfaces-6: `CapRef` and `Error` are integers (the success status is `abi::OK`); the `Error` decode is `TryFrom<u64>`; there is no shared-memory layout yet, so no `#[repr(C)]` rule applies and the plan says so.
- **Goals and scenarios (ADR 0003):** no effect on S1 to S4 or a role-2 goal: a table with one kind and no call path rules nothing out; a memory range keeps the physical-name hindrance of ADR 0007: the base is readable only with the **address** right (R17).
- **Hardware and specification assumptions:** none per architecture. seL4's manual (version 17.0.0, §3.1.5 and the object chapters) is read for R15; it is not in `reference/text/`, so the plan fetches it from the publisher and cites section numbers, and the claims about it are *unverified* until then.
- **Testing level:** host unit tests and the model check for the table; QEMU for the boot demo on all three architectures (and their CI `boot (<arch>)` jobs); Kani on the host.
- **Performance:** none measured. The boot demo's 8 slots are 8 × the slot size on the 16 KiB stack; the plan records the slot's `size_of` and the stack bound is a test (031-R16).
- **Documentation:** `crates/abi/README.md` and `crates/kernel/README.md` list the new modules; the `abi` crate doc stops saying "empty"; ADR 0012 gets the annotation of §4.9; `xtask/README.md`'s `run` row names the second required line.
- **Policy changes:** none. The `xtask` boot marker is a check's input, not a policy; no `check-*` command changes beyond the `run` marker. Adding `cfg(kani)` to the lint table's `check-cfg` is a lint configuration edit that `check-unsafe` does not read; the plan confirms that.

## 7. Alternatives considered

- **A minimal ticket lock in this chunk** (ADR 0012's literal reading): rejected by the maintainer; it cannot be exercised with one core and adds the obligations that need a second core to test.
- **A free list of unused ranges inside a memory range** instead of the child scan: constant work to find space, but the caller names the range (ADR 0007's *outside source* error), so a free list still needs the overlap check, and adds a second structure to keep consistent. Rejected for this chunk; the child scan is bounded by the table.
- **A bump pointer** (carve from the end of the unused space): constant work, but a delete of a middle child leaves a hole that is not reused until the later children go. Rejected: a delete must return its range.
- **A singly linked child list**: delete is then bounded by the number of siblings. Rejected for the doubly linked list; the cost is two indices per slot.
- **Wrapping the generation** instead of retiring a slot: rejected, a wrapped generation revives a stale reference (the issue's own requirement).
- **A 16-bit index and a 48-bit generation, or a 32-bit reference**: rejected by the maintainer's choice of 32 and 32.
- **Rights and kind inside the reference**: rejected; the slot is the authority and a copy in the word would be a claim to re-check.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 031-R1 | Host tests on `abi::CapRef`: round trip, generation 0 refused, `u64::MAX` is not a table reference |
| 031-R2 | Host tests, one per refusal of §4.5 (bad word, index past the table, empty slot, retired slot, old generation) |
| 031-R3 | Host tests: delete then old reference stale; a slot at generation `u32::MAX` retires (the slot is built at that generation by a test-only constructor) and a later derive into it is `SlotOccupied`; the model's variant "delete does not raise the generation" |
| 031-R4, R5, R8 | Host tests, one per refusal of §4.6 (specs-3: one test per row), including empty rights and a rights bit outside the five |
| 031-R6 | Host tests: `HasChildren`; delete returns the range (a derive of the same range succeeds); the model |
| 031-R7 | Host tests on `inspect` for a root, a child, a range without **address** (`base` is `None`), and each refusal |
| 031-R17 | Host tests: two tables that differ only in a root's base give the same results for every operation on a derived child without **address** (including `OutsideSource` against `SlotOccupied` ordering); `inspect` of such a child has `base: None`; the model and Kani use offsets |
| 031-R9 | A test counts slot accesses through a test-only counter for delete, inspect and derive with the most children; the plan names how |
| 031-R10 | The model comparison (checks the invariants after each step), and the Kani harness |
| 031-R11 | `cargo xtask test`: the comparison over every state reachable in at most 5 operations, and `cargo xtask test --release --include-ignored` (CI's second test step) to 6, and each fault variant rejected (the test prints `rejected` per variant, as the spike's) |
| 031-R12 | Review: `git diff main...HEAD -- crates/abi` read against the list; a test that `abi` exports no constant named for a version or an operation is not made (the absence is what a reviewer checks) |
| 031-R13 | `cargo xtask run --arch x86_64`, `--arch aarch64`, `--arch riscv64` (output in the log, with the commit, specs-4); the same with the demo's expected value for one step changed, which fails on all three (a log entry, specs-11); `xtask` unit tests for the marker; the CI `boot (<arch>)` jobs |
| 031-R14 | `cargo xtask check-unsafe` and `cargo xtask ci` |
| 031-R15 | A log entry listing seL4's refusals compared, each kept or dropped, from the manual fetched from the publisher |
| 031-R16 | A host test of `size_of::<Slot>()` |
| Kani (goal) | `cargo kani` on the harness, output in the log with the commit; or the reason it cannot run |
| §4.9 | `git diff main...HEAD -- docs/adr/0012-capability-table-serialisation.md` shows only an annotation; `cargo xtask check-docs` |

## 9. Done when

- [x] The table, its memory-range kind, derive, inspect and delete exist in `kernel`, with host tests for each refusal.
- [x] The reference-model check passes, and each broken variant is rejected.
- [x] The boot prints the operations' results on all three architectures, and `cargo xtask run --arch <arch>` checks them.
- [x] `abi` holds the status codes and the reference type, and no interface version, probe or operation number.
- [x] Kani has been tried on the table, with its result or the reason it could not run in the chunk log.
- [x] §4 records each decision of the issue's list: the reference split and wrap (§4.2), unused space (§4.7), delete's bound and the parent links (§4.4, §4.6), maximum depth (§4.6), empty rights (§4.6), the Rust names and result types (§4.1 to §4.6), what `abi` leaves unassigned (§2), and the one lookup for speculation hardening (§4.5).
- [x] ADR 0012 carries the annotation of §4.9.
- [x] `cargo xtask ci` passes (exit 0 at d50eced).

## 10. Open questions

None. The remaining "Mine" and "main session's call" items are listed at the approval.

## 11. Prior art and sources

- [ADR 0007](../../adr/0007-exokernel-interface.md) decisions 4, 5, 7 and the Operations table; the note's [C.3](../../research/exokernel-interface/c-capabilities.md#c3-derivation-deletion-and-what-a-derivation-records) and C.8.
- [ADR 0012](../../adr/0012-capability-table-serialisation.md) and [ADR 0009](../../adr/0009-interposition-placement-and-first-feature.md) ("Constraints on M3 and M5").
- The spike [`spikes/capability-model/`](../../../spikes/capability-model/README.md) as a design to test again; no code is copied from it (ADR 0001): the table here is written new, with generations, carved ranges and a doubly linked child list that the spike does not have.
- seL4 manual 17.0.0, the untyped and CNode chapters (R15): read from the publisher, never copied.
