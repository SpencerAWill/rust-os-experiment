/* Link script for the riscv64 image on QEMU `virt`: one loadable segment at the address OpenSBI
 * jumps to, VMA = LMA (the MMU is off; the higher-half link comes with paging). */
ENTRY(_start)

PHDRS
{
    image PT_LOAD FLAGS(7);
}

SECTIONS
{
    . = 0x80200000;
    __image_start = .;

    .text : ALIGN(4) {
        *(.text._start)
        *(.text .text.*)
    } :image

    .rodata : ALIGN(8) {
        *(.rodata .rodata.*)
        *(.srodata .srodata.*)
    } :image

    .data : ALIGN(8) {
        *(.data .data.*)
        *(.sdata .sdata.*)
    } :image

    .bss (NOLOAD) : ALIGN(8) {
        __bss_start = .;
        *(.sbss .sbss.*)
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(8);
        __bss_end = .;
    } :image

    .stack (NOLOAD) : ALIGN(16) {
        . += 16K;
        __stack_top = .;
    } :image

    /* The frame allocator's arena (chunk 033): 256 frames, 1 MiB, from the `.arena` static in
     * `entry`. NOLOAD (no file bytes); `. = ...` fails the link if the static grows. */
    .arena (NOLOAD) : ALIGN(4096) {
        __arena_start = .;
        *(.arena)
        . = __arena_start + 0x100000;
        __arena_end = .;
    } :image

    __image_end = .;

    /DISCARD/ : {
        *(.eh_frame .eh_frame_hdr .comment)
    }
}
