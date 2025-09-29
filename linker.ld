ENTRY(_start)

SECTIONS {
    . = 0x80000;
    __start = .;
    __start_text = .;
    .text : 
    {
        KEEP(*(.text.boot))
        *(.text*)
    }
    . = ALIGN(4096);

    __rodata_start = .;
    .rodata :
    {
        *(.rodata*)
    }
    . = ALIGN(4096);
    __rodata_end = .;

    __data_start = .;
    .data :
    {
        *(.data*)
    }
    . = ALIGN(4096);
    __data_end = .;

    /* Maybe add bss later, but I doubt it will be needed - I'm just going to initialise everything */
    __end = .;
}