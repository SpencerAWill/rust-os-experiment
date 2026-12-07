/* riscv64 `virt` without firmware (-bios none): the image links at the start of RAM and the
   hart enters it in M-mode. One load segment; the stack is an output section inside it. */
ENTRY(_start)
PHDRS { image PT_LOAD FLAGS(7); }
SECTIONS
{
    . = 0x80000000;
    .text : { *(.text._start) *(.text .text.*) } :image
    .rodata : { *(.rodata .rodata.*) } :image
    .data : { *(.data .data.* .sdata .sdata.*) } :image
    .bss : ALIGN(16) { *(.sbss .sbss.*) *(.bss .bss.*) *(COMMON) } :image
    .stack (NOLOAD) : ALIGN(16) { . += 0x4000; __stack_top = .; } :image
    /DISCARD/ : { *(.comment) *(.eh_frame*) }
}
