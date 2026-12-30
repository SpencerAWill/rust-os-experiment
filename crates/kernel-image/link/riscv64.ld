/* Link script for the riscv64 image on QEMU `virt`. The image is linked in the high half, at
 * KERNEL_OFFSET + 0x8020_0000 (spec 050 section 4.1, ADR 0014), and loaded at 0x8020_0000, where
 * OpenSBI jumps. `_start` runs at physical addresses, turns Sv39 on and jumps high. The one
 * segment is RWE: the permissions come from the page tables. `.text`, `.rodata`, `.user_text`
 * and `.data` start on page boundaries so that the tables can map each with its own
 * permissions. */
ENTRY(_start_phys)

/* A copy of `kernel::mem::layout::RISCV64.offset`: a link script cannot read a Rust constant. It
 * gives each section its physical load address. */
KERNEL_OFFSET = 0xffffffc000000000;

PHDRS
{
    image PT_LOAD FLAGS(7);
}

SECTIONS
{
    . = 0xffffffc080200000;
    __image_start = .;

    .text : AT(ADDR(.text) - KERNEL_OFFSET) ALIGN(4096) {
        __text_start = .;
        KEEP(*(.text._start))
        *(.text .text.*)
    } :image
    . = ALIGN(4096);
    __text_end = .;

    .rodata : AT(ADDR(.rodata) - KERNEL_OFFSET) ALIGN(4096) {
        __rodata_start = .;
        *(.rodata .rodata.*)
        *(.srodata .srodata.*)
    } :image
    . = ALIGN(4096);
    __rodata_end = .;

    /* The user test program's own pages. */
    .user_text : AT(ADDR(.user_text) - KERNEL_OFFSET) ALIGN(4096) {
        __user_text_start = .;
        KEEP(*(.user_text))
        . = ALIGN(4096);
        __user_text_end = .;
    } :image

    .data : AT(ADDR(.data) - KERNEL_OFFSET) ALIGN(4096) {
        __data_start = .;
        *(.data .data.*)
        *(.sdata .sdata.*)
    } :image

    .bss (NOLOAD) : AT(ADDR(.bss) - KERNEL_OFFSET) ALIGN(8) {
        __bss_start = .;
        *(.sbss .sbss.*)
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(8);
        __bss_end = .;
    } :image

    /* The 16 KiB kernel stack, aligned to 32 KiB (spec 050 section 4.6), with the guard page
     * directly below it (section 4.3). The trap stub in `hw::riscv64` tests a frame against
     * `__stack_bottom` and the 16 KiB size. */
    .stack ALIGN(. + 4096, 32768) (NOLOAD) : AT(ADDR(.stack) - KERNEL_OFFSET) {
        __stack_bottom = .;
        . += 16K;
        __stack_top = .;
    } :image
    __guard_start = __stack_bottom - 4096;
    __guard_end = __stack_bottom;

    /* The frame allocator's arena (chunk 033): 256 frames, 1 MiB, from the `.arena` static in
     * `entry`. NOLOAD (no file bytes); `. = ...` fails the link if the static grows. */
    .arena (NOLOAD) : AT(ADDR(.arena) - KERNEL_OFFSET) ALIGN(4096) {
        __arena_start = .;
        *(.arena)
        . = __arena_start + 0x100000;
        __arena_end = .;
    } :image

    __image_end = .;

    /* The entry point as QEMU's loader needs it: the physical address of `_start`. */
    _start_phys = _start - KERNEL_OFFSET;

    ASSERT(__guard_start >= __bss_end, "the guard page overlaps .bss")
    ASSERT(__stack_top - __stack_bottom == 16K, "the stack must be 16 KiB")
    ASSERT(__stack_bottom % 32768 == 0, "the stack must be aligned to 32 KiB")
    ASSERT(__image_end % 4096 == 0, "the image must end on a page boundary")

    /DISCARD/ : {
        *(.eh_frame .eh_frame_hdr .comment)
    }
}
