.section .text._start
.global _start

_start:
    bl main
    mov x8, #3
    svc #0
