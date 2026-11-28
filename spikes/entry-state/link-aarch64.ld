/* aarch64 `virt`: RAM starts at 0x4000_0000. QEMU may place the device tree
   there (not measured, see the chunk's log.md), so the image links 2 MiB above
   to stay clear. */
ENTRY(_start)
SECTIONS
{
    . = 0x40200000;
    .text : { *(.text._start) *(.text .text.*) }
    .rodata : { *(.rodata .rodata.*) }
    .data : { *(.data .data.*) }
    .bss : ALIGN(16) {
        __bss_start = .;
        *(.bss .bss.*) *(COMMON)
        __bss_end = .;
    }
    .stack (NOLOAD) : ALIGN(16) {
        . += 0x4000;
        __stack_top = .;
    }
    /DISCARD/ : { *(.comment) *(.eh_frame*) }
}
