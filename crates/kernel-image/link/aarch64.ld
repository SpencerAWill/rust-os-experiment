/* Link script for the aarch64 image on QEMU `virt`: one loadable segment 2 MiB into RAM (RAM
 * starts at 0x4000_0000, where QEMU may place the device tree), VMA = LMA (the MMU is presumed off at entry, not read back; the
 * higher-half link comes with paging). The segment is RWE for now; W^X comes with paging. */
ENTRY(_start)

PHDRS
{
    image PT_LOAD FLAGS(7);
}

SECTIONS
{
    . = 0x40200000;
    __image_start = .;

    .text : ALIGN(4) {
        *(.text._start)
        *(.text .text.*)
    } :image

    .rodata : ALIGN(8) {
        *(.rodata .rodata.*)
    } :image

    .data : ALIGN(8) {
        *(.data .data.*)
    } :image

    .bss (NOLOAD) : ALIGN(8) {
        __bss_start = .;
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
