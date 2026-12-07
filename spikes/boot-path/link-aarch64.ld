/* aarch64 `virt`: RAM starts at 0x4000_0000 (the devicetree may sit there, so the image links
   2 MiB above). One load segment; the stack is an output section inside it. */
ENTRY(_start)
PHDRS { image PT_LOAD FLAGS(7); }
SECTIONS
{
    . = 0x40200000;
    .text : { *(.text._start) *(.text .text.*) } :image
    .rodata : { *(.rodata .rodata.*) } :image
    .data : { *(.data .data.*) } :image
    .bss : ALIGN(16) { *(.bss .bss.*) *(COMMON) } :image
    .stack (NOLOAD) : ALIGN(16) { . += 0x4000; __stack_top = .; } :image
    /DISCARD/ : { *(.comment) *(.eh_frame*) }
}
