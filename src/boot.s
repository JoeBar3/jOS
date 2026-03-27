.section ".text.boot"
.globl _start

// general purpose + link register + sp + pc + ttbr0 + spsr + xzr (padding)
.equ CONTEXT_SIZE, (30*8) + 8 + 8 + 8 + 8 + 8 + 8

// general purpose + link register + sp + pc + ttbr0 + spsr + elr + far + xzr (padding)
.equ TRAP_CONTEXT_SIZE, (30*8) + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8

// Page table entry values.
.equ PTE_VALID,        (1 << 0)
.equ PTE_TABLE,        (1 << 1) // Indicates table entry.
.equ PTE_NORMAL_MEM,   (0 << 2) // MAIR Index 0 (normal memory).
.equ PTE_DEVICE_MEM,   (1 << 2) // MAIR Index 1 (nGnRnE).
.equ PTE_AF,           (1 << 10) // Access Flag, used to determine which memory to swap out.
.equ PTE_PXN,          (1 << 53) // Privileged Execute Never.
.equ PTE_UXN,          (1 << 54) // User Execute Never.

// 16-bit AS (process IDs), 40-bit physical addr, 4KB page size TTBR1, Inner shareable TTBR1, Outer cacheable TTBR1,
// Inner cacheable TTBR1, 48-bit virtual address TTBR1, 4KB page size TTBR0, Inner shareable TTBR0, 
// Outer Cacheable TTBR0, Inner cacheable TTBRO0, 48-bit virtual address TTBR0.
.equ TCR_VAL, (1 << 36) | (2 << 32) | (2 << 30) | (3 << 28) | (1 << 26) |(1 << 24) | (16 << 16)| (0 << 14) | (3 << 12) |(1 << 10) | (1 << 8)  | (16 << 0)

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
    eret

_el2_start:
    // Clear BSS (keeps page tables from being corrupted)
    adrp x0, __bss_start
    add x0, x0, #:lo12:__bss_start
    adrp x1, __bss_end
    add x1, x1, #:lo12:__bss_end
bss_loop:    
    cmp x0, x1
    bge bss_cleared
    str xzr, [x0], #8
    b bss_loop
bss_cleared:
    // Disable L1 Caches
    mrs x0, SCTLR_EL1
    bic x0, x0, #(0x1 << 2) // Disable D Cache.
    msr SCTLR_EL1, x0

    mov x0, #0x0 // X0 = Cache level
set_cache_clear:
    msr CSSELR_EL1, x0 // 0x0 for L1 Dcache 0x2 for L2 Dcache.
    isb
    mrs x4, CCSIDR_EL1 // Read Cache Size ID.
    and x1, x4, #0x7
    add x1, x1, #0x4 // x1 = Cache Line Size.
    ldr x3, =0x7FFF
    and x2, x3, x4, lsr #13 // x2 = Cache Set Number – 1.
    ldr x3, =0x3FF
    and x3, x3, x4, lsr #3 // x3 = Cache Associativity Number – 1.
    clz w4, w3 // x4 = way position in the CISW instruction.

    mov x5, #0 // x5 = way counter way_loop.
way_loop:
    mov x6, #0 // x6 = set counter set_loop.
set_loop:
    lsl x7, x5, x4
    orr x7, x0, x7 // Set way.
    lsl x8, x6, x1
    orr x7, x7, x8 // Set set.
    dc cisw, x7 // Clean and Invalidate cache line.
    add x6, x6, #1 // Increment set counter.
    cmp x6, x2 // Last set reached yet?
    ble set_loop // If not, iterate set_loop,
    add x5, x5, #1 // else, next way.
    cmp x5, x3 // Last way reached yet?
    ble way_loop // If not, iterate way_loop.

    mov x1, #2
    cmp x0, x1
    beq cache_invalidated
    mov x0, #2
    b set_cache_clear

cache_invalidated:
    msr SCTLR_EL1, X0
    adr x0, _el2_vector
    msr VBAR_EL2, x0
    msr SCTLR_EL1, xzr
    mrs x0, HCR_EL2
    orr x0, x0, #(1<<31)
    msr HCR_EL2, x0
    ldr x0, =_el1_start
    // Set kernel to EL1 start point
    msr ELR_EL2, x0
    // Set EL1 sp
    ldr x0, =_stack_end_el1
    msr SP_EL1, x0
    // Set endianness, disable interrupts, set return to EL1
    mov x0, #0x3C5
    msr SPSR_EL2, x0
    mrs x0, CurrentEL
    mrs x0, CPACR_EL1
    // Set 
    mov x0, #0xFF
    msr MAIR_EL1, x0
    // Set 16-bit address space identifier, outer writeback cacheable,
    // T0 4KB, T1 4KB, 
    ldr x0, = TCR_VAL
    msr TCR_EL1, x0
    // Load page table addresses.
    adrp x0, _top_level_kernel_table
    adrp x1, _identity_table
    adrp x2, _l1_kernel_table

    // Set first entry in L0 table.
    orr x3, x2, #0x3 // Flag for table entry
    str x3, [x0]
    str x3, [x1]

    // Populate L1 blocks -- Pi 4
    ldr x3, = (PTE_UXN | PTE_AF | PTE_NORMAL_MEM | PTE_VALID)
    mov x4, xzr
    mov x5, #2 // Qemu has 2GB Ram, so only mapping that.
    mov x6, x2 // Copy table pointer.
    mov x7, #(1<<30) // 1GB.

normal_ram_loop:
    orr x8, x4, x3 // Address || Flags
    str x8, [x6], #8 // Increment 64-bits.
    add x4, x4, x7 // 1GB.
    sub x5, x5, 1
    cbnz x5, normal_ram_loop

    ldr x3, = (PTE_UXN | PTE_PXN | PTE_AF | PTE_DEVICE_MEM | PTE_VALID)
    mov x4, #(1 << 31) | (1 << 30) // Move to 3GB range (where I/O space is).
    orr x5, x4, x3 // Address || Flags
    mov x6, x2
    str x5, [x6, #0x18]

    // Periph memory - Pi 4 address range (0xfe000000 - 0xffffffff)

    /* Populate L1 blocks -- Pi 5
    ldr x3, = (PTE_UXN | PTE_AF | PTE_NORMAL_MEM | PTE_VALID)
    mov x4, xzr
    mov x5, #8 // 8 GB Pi 4.
    mov x6, x2 // Copy table pointer.
    mov x7, #(1<<30) // 1GB.

normal_ram_loop:
    orr x8, x4, x3 // Address || Flags
    str x8, [x6], #8 // Increment 64-bits.
    add x4, x4, x7 // 1GB.
    sub x5, x5, 1
    cbnz x5, normal_ram_loop

    // Local peripherals - 0x1040000000, 65th block 0x208
    ldr x3, = (PTE_UXN | PTE_PXN | PTE_AF | PTE_DEVICE_MEM | PTE_VALID)
    mov x6, x2
    mov x4, #(65 << 30)
    orr x5, x4, x3
    str x5, [x6, 0x208]

    // Pi 5 I/O space starts at 0x1f00000000, 124th block 0x3E0
    mov x4, #(124 << 30)
    orr x5, x4, x3 // Address || Flags
    str x5, [x6, 0x3E0]
    */

    // Set physical page addresses.
    adrp x0, _top_level_kernel_table
    msr TTBR1_EL1, x0
    adrp x0, _identity_table
    msr TTBR0_EL1, x0

    // Allow cache coherency
    mrs x0, S3_1_C15_C2_1
    orr x0, x0, #(1 << 6)
    msr S3_1_C15_C2_1, x0

    // Enable instruction cache, data cache, mmu.
    ldr x0, = (1 << 12) | (1 << 2) | (1) 
    msr SCTLR_EL1, x0
    dsb sy
    isb
    // Don't want fp in the kernel, at least not in most of it.
    // orr x0, x0, #(0x3 << 20)
    // msr CPACR_EL1, x0
    mov x0, #3
    msr CNTHCTL_EL2, x0
    eret

_el1_start:
    ldr x0, =_el1_vector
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
    msr daifset, #2
    b _el1_irq_current

.balign 0x80
_el1_fiq_current:
    b _el1_fiq_current

.balign 0x80
_el1_serror_current:
    b _el1_serror_current

.balign 0x80
_el1_sync_lower_aarch64:
    sub sp, sp, TRAP_CONTEXT_SIZE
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
    mrs x0, ELR_EL1
    mrs x1, TTBR0_EL1
    stp x0, x1, [sp, #16 * 16]
    mrs x0, SPSR_EL1
    mrs x1, ESR_EL1
    stp x0, x1, [sp, #16 * 17]
    mrs x0, FAR_EL1
    stp x0, xzr, [sp, #16 * 18]

    // Load trap_frame into first arg
    mov x0, sp

    bl direct_sync_trap

    mov sp, x0
    ldp x0, x1, [sp, #16 * 18]
    msr FAR_EL1, x0
    ldp x0, x1, [sp, #16 * 17]
    msr SPSR_EL1, x0
    msr ESR_EL1, x1
    ldp x0, x1, [sp, #16 * 16]
    msr TTBR0_EL1, x1
    msr ELR_EL1, x0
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

    add sp, sp, TRAP_CONTEXT_SIZE
_trap_return_to_el0:
    eret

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
    mrs x0, ELR_EL1
    mrs x1, TTBR0_EL1
    stp x0, x1, [sp, #16 * 16]
    mrs x0, SPSR_EL1
    stp x0, xzr, [sp, #16 * 17]

    // Load context into first arg
    mov x0, sp

    bl direct_interrupts

    mov sp, x0
    
restore_context_irq:
    ldp x0, x1, [sp, #16 * 17]
    msr SPSR_EL1, x0
    ldp x0, x1, [sp, #16 * 16]
    msr TTBR0_EL1, x1
    msr ELR_EL1, x0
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

.section ".bss"
.balign 4096
_top_level_kernel_table:
    .space 4096
_identity_table:
    .space 4096
_l1_kernel_table:
    .space 4096

// Come back and add padding between the stacks and some form of trap.
.section ".bss.stack"
.p2align 12
_stack_start_el1:
    .space 0x4000
_stack_end_el1:
.p2align 12