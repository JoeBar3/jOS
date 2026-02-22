.section ".text.boot"
.globl _start
.type _start, %function

// general purpose + link register + SP_EL0 (only for alignment purposes really)
.equ CONTEXT_SIZE, (30*8) + 8 + 8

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
    // Page Frame allocator is big so this is too far away for adr now.
    adrp x0, _stack_end_el2
    add x0, x0, #:lo12:_stack_end_el2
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
    adrp x0, _stack_end_el1
    add x0, x0, #:lo12:_stack_end_el1
    msr SP_EL1, x0
    // Set endianness, disable interrupts, set return to EL1
    mov x0, #0x3C5
    msr SPSR_EL2, x0
    mrs x0, CurrentEL
    mrs x0, CPACR_EL1
    // Don't want fp in the kernel, at least not in most of it.
    // orr x0, x0, #(0x3 << 20)
    // msr CPACR_EL1, x0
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
// This is where interrupts go.
// NOT SAVING SPSR AND ELR SO DO NOT NEST!!!!!!!!!!
    sub sp, sp, CONTEXT_SIZE
    stp x0, x1, [sp, #16 * 0]
    stp x2, x3, [sp, #16 * 1]
    stp x4, x5, [sp, #16 * 2]
    stp x6, x7, [sp, #16 * 3]
    stp x8, x9, [sp, #16 * 4]
    stp x10, x11, [sp, #16 * 5]
    stp x12, x13, [sp, #16 * 6]
    stp x14, x15, [sp, #16 * 7]
    stp x16, x17, [sp, #16 * 8]
    stp x18, x19, [sp, #16 * 9]
    stp x20, x21, [sp, #16 * 10]
    stp x22, x23, [sp, #16 * 11]
    stp x24, x25, [sp, #16 * 12]
    stp x26, x27, [sp, #16 * 13]
    stp x28, x29, [sp, #16 * 14]
    mrs x0, SP_EL0
    stp x30, x0, [sp, #16 * 15]

    bl direct_interrupts

    ldp x30, x0, [sp, #16 * 15]
    msr SP_EL0, x0
    ldp x28, x29, [sp, #16 * 14]
    ldp x26, x27, [sp, #16 * 13]
    ldp x24, x25, [sp, #16 * 12]
    ldp x22, x23, [sp, #16 * 11]
    ldp x20, x21, [sp, #16 * 10]
    ldp x18, x19, [sp, #16 * 9]
    ldp x16, x17, [sp, #16 * 8]
    ldp x14, x15, [sp, #16 * 7]
    ldp x12, x13, [sp, #16 * 6]
    ldp x10, x11, [sp, #16 * 5]
    ldp x8, x9, [sp, #16 * 4]
    ldp x6, x7, [sp, #16 * 3]
    ldp x4, x5, [sp, #16 * 2]
    ldp x2, x3, [sp, #16 * 1]
    ldp x0, x1, [sp, #16 * 0]

    add sp, sp, CONTEXT_SIZE
    eret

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

// Come back and add padding between the stacks and some form of trap.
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