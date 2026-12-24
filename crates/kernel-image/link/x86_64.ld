/* Link script for the x86_64 image booted by Limine: three loadable segments in the higher half,
 * 2 MiB above Limine's floor (0xffffffff80000000), each on a 4 KiB boundary so that Limine maps
 * the flags as given and no segment is both writable and executable. The ELF is ET_EXEC (no
 * PT_DYNAMIC): a static PIE would let Limine slide it. `.limine_requests` is in the writable
 * segment because Limine writes the base-revision word. `__text_*` (which include `.user_text`),
 * `__rodata_*` and `__data_start` .. `__image_end` are the ranges the `boot-paging` page tables
 * map (spec 033 section 4.5). */
ENTRY(_start)

PHDRS
{
    text   PT_LOAD FLAGS(5);  /* R X */
    rodata PT_LOAD FLAGS(4);  /* R */
    data   PT_LOAD FLAGS(6);  /* R W */
}

SECTIONS
{
    . = 0xffffffff80200000;
    __image_start = .;

    .text : ALIGN(4096) {
        __text_start = .;
        *(.text._start)
        *(.text .text.*)
    } :text

    /* The ring-3 test program (chunk 038, `hw::x86_64`, feature `test-entry`): its own output
     * section, page-aligned at both ends and holding nothing else, so the page tables can map it
     * user read-execute while the kernel's alias stays read-execute. `__text_end` is after it:
     * the kernel's text range includes these pages. */
    .user_text : ALIGN(4096) {
        __user_text_start = .;
        KEEP(*(.user_text))
        . = ALIGN(4096);
        __user_text_end = .;
    } :text
    __text_end = .;

    .rodata : ALIGN(4096) {
        __rodata_start = .;
        *(.rodata .rodata.*)
        __rodata_end = .;
    } :rodata

    .limine_requests : ALIGN(4096) {
        __data_start = .;
        KEEP(*(.limine_requests))
    } :data

    .data : ALIGN(8) {
        *(.data .data.*)
        *(.got .got.*)
    } :data

    .bss (NOLOAD) : ALIGN(8) {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(8);
        __bss_end = .;
    } :data

    .stack (NOLOAD) : ALIGN(16) {
        . += 16K;
        __stack_top = .;
    } :data

    /* The frame allocator's arena (chunk 033): 256 frames, 1 MiB, from the `.arena` static in
     * `entry`. NOLOAD (no file bytes); `. = ...` fails the link if the static grows. */
    .arena (NOLOAD) : ALIGN(4096) {
        __arena_start = .;
        *(.arena)
        . = __arena_start + 0x100000;
        __arena_end = .;
    } :data

    __image_end = .;

    ASSERT(__user_text_start % 4096 == 0 && __user_text_end % 4096 == 0, ".user_text must be page-aligned")
    ASSERT(__user_text_end - __user_text_start <= 4096, ".user_text must be at most one page")

    /DISCARD/ : {
        *(.eh_frame .eh_frame_hdr .comment .note .note.*)
    }
}
