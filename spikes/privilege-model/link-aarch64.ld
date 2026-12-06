/* aarch64 `virt`: RAM starts at 0x4000_0000 (the device tree may sit there, so the core links
   2 MiB above). Memory is cut into 2 MiB blocks so the page tables can give the core and the
   guest separate ones: block 1 (0x4020_0000) holds the core, its stack and its tables, block 2
   (0x4040_0000) holds only the guest, and block 3 (0x4060_0000) is left unmapped on purpose. */
ENTRY(_start)
PHDRS { core PT_LOAD FLAGS(7); guest PT_LOAD FLAGS(7); }
SECTIONS
{
    . = 0x40200000;
    .text : { *(.text._start) *(.text .text.*) } :core
    .rodata : { *(.rodata .rodata.*) } :core
    .data : { *(.data .data.*) } :core
    .bss : ALIGN(16) {
        __bss_start = .;
        *(.bss .bss.*) *(COMMON)
        __bss_end = .;
    } :core
    .stack (NOLOAD) : ALIGN(16) {
        . += 0x4000;
        __stack_top = .;
    } :core
    /* Moving back to 0x4040_0000 fails the link if the core outgrows its block. */
    . = 0x40400000;
    .guest : { *(.guest) } :guest
    /DISCARD/ : { *(.comment) *(.eh_frame*) }
}
