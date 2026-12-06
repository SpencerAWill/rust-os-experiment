/* riscv64 `virt` with OpenSBI (-bios default): the firmware sits at the start of RAM
   (0x8000_0000) and jumps to the next stage at 0x8020_0000. One load segment; the two stacks
   (boot hart, second hart) are an output section inside it. */
ENTRY(_start)
PHDRS { image PT_LOAD FLAGS(7); }
SECTIONS
{
    . = 0x80200000;
    .text : { *(.text._start) *(.text .text.*) } :image
    .rodata : { *(.rodata .rodata.*) } :image
    .data : { *(.data .data.* .sdata .sdata.*) } :image
    .bss : ALIGN(16) { *(.sbss .sbss.*) *(.bss .bss.*) *(COMMON) } :image
    .stack (NOLOAD) : ALIGN(16) {
        . += 0x4000; __stack_top = .;
        . += 0x4000; __stack2_top = .;
    } :image
    /DISCARD/ : { *(.comment) *(.eh_frame*) }
}
