/* riscv64 `virt` without firmware (-bios none): link at the start of DRAM. */
ENTRY(_start)
SECTIONS
{
    . = 0x80000000;
    .text : { *(.text._start) *(.text .text.*) }
    .rodata : { *(.rodata .rodata.*) }
    .data : { *(.data .data.*) *(.sdata .sdata.*) }
    .bss : ALIGN(16) {
        __bss_start = .;
        *(.sbss .sbss.*) *(.bss .bss.*) *(COMMON)
        __bss_end = .;
    }
    .stack (NOLOAD) : ALIGN(16) {
        . += 0x4000;
        __stack_top = .;
    }
    /DISCARD/ : { *(.comment) *(.eh_frame*) }
}
