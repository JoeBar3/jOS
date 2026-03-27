.section .text._start
.global _start

_start:
// Need to clear bss or bad things happen.
    adr x2, __bss_start
    adr x3, __bss_end
    cmp x2, x3
.bss_loop:
    strb wzr, [x2], #1
    cmp x2, x3
    blt .bss_loop
.bss_done:
    bl main
    mov x8, #3
    svc #0
