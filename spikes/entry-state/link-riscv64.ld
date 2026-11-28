/* riscv64 `virt` with OpenSBI: the firmware sits at the start of DRAM
   (0x8000_0000) and jumps to the next stage at 0x8020_0000. */
ENTRY(_start)
SECTIONS
{
    . = 0x80200000;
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
