.section ".text.boot"
.globl _start
.type _start, %function

_start:
    // Need to check if we are in EL3 (Qemu) or EL2.
    mrs x0, CurrentEL
    cmp x0, #12
    bne _el2_start

    adr x0, _el3_vector
    msr VBAR_EL3, x0

    msr SCTLR_EL2, xzr
    msr HCR_EL2, xzr
    
    mrs x0, SCR_EL3
    orr x0, x0, #(1<<10)
    orr x0, x0, #1
    msr SCR_EL3, x0
    mov x0, #0x3C9
    msr SPSR_EL3, x0
    adr x0, _el2_start
    msr ELR_EL3, x0
    adr x0, _stack_end_el2

    // Need to set interrupts to group 0 here. Rust code is not allowed.
    ldr     x1, =0xFF841000
    mov     w2, #0xFFFFFFFF
    str     w2, [x1, #0x80]
    str     w2, [x1, #0x84]
    str     w2, [x1, #0x88]
    str     w2, [x1, #0x8C]
    str     w2, [x1, #0x90]
    eret

_el2_start:
    mrs x0, CurrentEL
    adr x0, _el2_vector
    msr VBAR_EL2, x0
    msr SCTLR_EL1, xzr
    mrs x0, HCR_EL2
    orr x0, x0, #(1<<31)
    msr HCR_EL2, x0
    adr x0, _el1_start
    // Set kernel to EL1 start point
    msr ELR_EL2, x0
    // Set EL1 sp
    adr x0, _stack_end_el1
    msr SP_EL1, x0
    // Set endianness, disable interrupts, set return to EL1
    mov x0, #0x3C5
    msr SPSR_EL2, x0
    mrs x0, CurrentEL
    mrs x0, CPACR_EL1
    orr x0, x0, #(0x3 << 20)
    msr CPACR_EL1, x0
    eret
    // do something about bss here

_el1_start:
    adr x0, _el1_vector
    msr VBAR_EL1, x0
    b kernel_main

halt:
    b halt

// if you got here really big problem!!!!!! - qemu only
.balign 0x800
_el3_vector:
_el3_sync_current_sp0:
    b _el3_sync_current_sp0

.balign 0x80
_el3_irq_current_sp0:
    b _el3_sync_current_sp0

.balign 0x80
_el3_fiq_current_sp0:
    b _el3_fiq_current_sp0

.balign 0x80
_el3_serror_current_sp0:
    b _el3_serror_current_sp0

.balign 0x80
_el3_sync_current:
    b _el3_sync_current

.balign 0x80
_el3_irq_current:
    b _el3_irq_current

.balign 0x80
_el3_fiq_current:
    b _el3_fiq_current

.balign 0x80
_el3_serror_current:
    b _el3_serror_current

.balign 0x80
_el3_sync_lower_aarch64:
    b _el3_sync_lower_aarch64

.balign 0x80
_el3_irq_lower_aarch64:
    b _el3_irq_lower_aarch64

.balign 0x80
_el3_fiq_lower_aarch64:
    b _el3_fiq_lower_aarch64

.balign 0x80
_el3_serror_lower_aarch64:
    b _el3_serror_lower_aarch64

.balign 0x80
_el3_sync_lower_aarch32:
    b _el3_sync_lower_aarch32

.balign 0x80
_el3_irq_lower_aarch32:
    b _el3_irq_lower_aarch32

.balign 0x80
_el3_fiq_lower_aarch32:
    b _el3_fiq_lower_aarch32

.balign 0x80
_el3_serror_lower_aarch32:
    b _el3_serror_lower_aarch32


// If you got here os problem
.balign 0x800
_el2_vector:
_el2_sync_current_sp0:
    b _el2_sync_current_sp0

.balign 0x80
_el2_irq_current_sp0:
    b _el2_sync_current_sp0

.balign 0x80
_el2_fiq_current_sp0:
    b _el2_fiq_current_sp0

.balign 0x80
_el2_serror_current_sp0:
    b _el2_serror_current_sp0

.balign 0x80
_el2_sync_current:
    b _el2_sync_current

.balign 0x80
_el2_irq_current:
    b _el2_irq_current

.balign 0x80
_el2_fiq_current:
    b _el2_fiq_current

.balign 0x80
_el2_serror_current:
    b _el2_serror_current

.balign 0x80
_el2_sync_lower_aarch64:
    b _el2_sync_lower_aarch64

.balign 0x80
_el2_irq_lower_aarch64:
    b _el2_irq_lower_aarch64

.balign 0x80
_el2_fiq_lower_aarch64:
    b _el2_fiq_lower_aarch64

.balign 0x80
_el2_serror_lower_aarch64:
    b _el2_serror_lower_aarch64

.balign 0x80
_el2_sync_lower_aarch32:
    b _el2_sync_lower_aarch32

.balign 0x80
_el2_irq_lower_aarch32:
    b _el2_irq_lower_aarch32

.balign 0x80
_el2_fiq_lower_aarch32:
    b _el2_fiq_lower_aarch32

.balign 0x80
_el2_serror_lower_aarch32:
    b _el2_serror_lower_aarch32



.balign 0x800
_el1_vector:
_el1_sync_current_sp0:
    b _el1_sync_current_sp0

.balign 0x80
_el1_irq_current_sp0:
    b _el1_sync_current_sp0

.balign 0x80
_el1_fiq_current_sp0:
    b _el1_fiq_current_sp0

.balign 0x80
_el1_serror_current_sp0:
    b _el1_serror_current_sp0

.balign 0x80
_el1_sync_current:
    b _el1_sync_current

.balign 0x80
_el1_irq_current:
    b _el1_irq_current

.balign 0x80
_el1_fiq_current:
    b _el1_fiq_current

.balign 0x80
_el1_serror_current:
    b _el1_serror_current

.balign 0x80
_el1_sync_lower_aarch64:
    b _el1_sync_lower_aarch64

.balign 0x80
_el1_irq_lower_aarch64:
    wahoo:
    add xzr, xzr, xzr
    b _el1_irq_lower_aarch64

.balign 0x80
_el1_fiq_lower_aarch64:
    b _el1_fiq_lower_aarch64

.balign 0x80
_el1_serror_lower_aarch64:
    b _el1_serror_lower_aarch64

.balign 0x80
_el1_sync_lower_aarch32:
    b _el1_sync_lower_aarch32

.balign 0x80
_el1_irq_lower_aarch32:
    b _el1_irq_lower_aarch32

.balign 0x80
_el1_fiq_lower_aarch32:
    b _el1_fiq_lower_aarch32

.balign 0x80
_el1_serror_lower_aarch32:
    b _el1_serror_lower_aarch32

.section ".bss.stack"
.p2align 12
_stack_start_el2:
    .space 0x4000
_stack_end_el2:
.p2align 12
_stack_start_el1:
    .space 0x4000
_stack_end_el1:
.p2align 12
_stack_start_el0:
    .space 0x4000
_stack_end_el0: