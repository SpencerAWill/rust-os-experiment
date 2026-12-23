---
applies_to:
  - "crates/**"
---
# Lessons: kernel crates

- Status: Living (2026-12-23)

- **kernel-1.** Code that can run with the aarch64 MMU off (trap handlers, early boot) uses plain `load` and `store` on a single core, never an atomic read-modify-write (`fetch_add`, `compare_exchange`, `update`): it compiles to `ldxr`/`stxr`, or `ldadd`/`cas` with LSE, and those may fault on Device memory (DFSC 0b110101, IMPLEMENTATION DEFINED, Arm ARM DDI 0487). *Why:* in 032 the nested-trap guard used `fetch_add`, QEMU TCG does not fault there, so every test and boot passed and only review found it; a later `fetch_add` would pass again. Check an image with `llvm-objdump -d | grep -cE 'ldxr|stxr|ldaxr|stlxr|ldadd|cas|swp'`; nothing runs that on every build. *From:* 032 · *Not enforced:* not yet; follow-up #205 · *Confirmed:* 2026-12-23
- **kernel-2.** An `asm!` block that installs a vector base or handler pointer (`msr vbar_el1`, `csrw stvec`, `lidt`) is not `nomem`, and its options are only those that are true: `nomem` lets the compiler move the earlier store of the handler address after the write, and `preserves_flags` is false if the template uses `xor` or `add`. *Why:* in 032 review found both on the install blocks. *From:* 032 · *Confirmed:* 2026-12-23
- **kernel-3.** A trap handler that reports through the console guards against faulting while reporting (a counter: first entry reports, second writes a marker, later ones park silently), and on aarch64 takes the interrupted `sp` from `SP_EL0` for the lower-EL and current-EL-`SP_EL0` vectors and from the frame top for the `SP_ELx` vectors. *Why:* in 032 a fault inside the report looped forever, and the aarch64 stub reported the handler's own stack as the interrupted `sp` for entries 0 to 3 and 8 to 15. *From:* 032 · *Confirmed:* 2026-12-23
