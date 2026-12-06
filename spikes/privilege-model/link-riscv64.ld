/* riscv64 `virt` with OpenSBI: the firmware sits at the start of DRAM (0x8000_0000, protected by
   PMP) and jumps to the next stage at 0x8020_0000. Memory is cut into 2 MiB blocks so the page
   tables can give the core and the guest separate ones: block 1 (0x8020_0000) holds the core, its
   stack and its tables, block 2 (0x8040_0000) holds only the guest, and block 3 (0x8060_0000) is
   left unmapped on purpose. */
ENTRY(_start)
PHDRS { core PT_LOAD FLAGS(7); guest PT_LOAD FLAGS(7); }
SECTIONS
{
    . = 0x80200000;
    .text : { *(.text._start) *(.text .text.*) } :core
    .rodata : { *(.rodata .rodata.*) } :core
    .data : { *(.data .data.*) *(.sdata .sdata.*) } :core
    .bss : ALIGN(16) {
        __bss_start = .;
        *(.sbss .sbss.*) *(.bss .bss.*) *(COMMON)
        __bss_end = .;
    } :core
    .stack (NOLOAD) : ALIGN(16) {
        . += 0x4000;
        __stack_top = .;
    } :core
    /* Moving back to 0x8040_0000 fails the link if the core outgrows its block. */
    . = 0x80400000;
    .guest : { *(.guest) } :guest
    /DISCARD/ : { *(.comment) *(.eh_frame*) }
}
