.section ".text.boot"
.globl _start

.org 0x80000

_start:
    ldr x0, _stack_start
    mov sp, x0
    bl kernel_main

halt:
    b halt

_stack_start:
    .space 2048
_stack_end: