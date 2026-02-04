/*
This file contains methods for setting up interrupts.
 */

const GIC_BASE_ADDR: u64 = 0xFF840000; // On pi 5 0x107FFF8000.
const GIC_DIST_BASE_ADDR: u64 = GIC_BASE_ADDR + 0x1000;
const GIC_DIST_CTRL: u64 = GIC_DIST_BASE_ADDR + 0x0;
const GIC_DIST_IGROUPR_UART: u64 = GIC_DIST_BASE_ADDR + 0x080 + (4 * (UART_INTERRUPT_ID as u64 / 32));
const GIC_DIST_ISENABLER_UART: u64 = GIC_DIST_BASE_ADDR + 0x100 + (4 * (UART_INTERRUPT_ID as u64 / 32));
const GIC_DIST_IPRIORITY_UART: u64 = GIC_DIST_BASE_ADDR + 0x400 + (4 * (UART_INTERRUPT_ID as u64 / 4));
const GIC_DIST_ITARGETSR_UART: u64 = GIC_DIST_BASE_ADDR + 0x800 + (4 * (UART_INTERRUPT_ID as u64 / 4));
const GIC_DIST_ICFGR_UART: u64 = GIC_DIST_BASE_ADDR + 0xC00 + (4 * (UART_INTERRUPT_ID as u64 / 16));
const GIC_CPU_BASE_ADDR: u64 = GIC_BASE_ADDR + 0x2000;
const GIC_CPU_CTRL: u64 = GIC_CPU_BASE_ADDR + 0x0;
const GIC_CPU_PMR: u64 = GIC_CPU_BASE_ADDR + 0x4;
const GIC_CPU_ACK: u64 = GIC_CPU_BASE_ADDR + 0xC;

const UART_LEVEL_TRIGGERED_MASK: u32 = 0xFFF3FFFF;
const UNMASK_ALL_INTERRUPTS: u32 = 0xFF;
const MASK_UART_TARGET: u32 = 0xFFFF00FF;
const UART_TARGET: u32 = 0x100;
const UART_ENABLE_GROUP_1: u32 = 1<<25;
const ENABLE_GIC_CTRL: u32 = 0x2;
const INTERRUPT_ID_MASK: u32 = 0x3FF; // Ignoring CPUID, because we are only using 1 core.

const UART_INTERRUPT_ID: u32 = 153;
// Try again with 153

/// Function to enable the interrupts required by this operating system architecturally
pub fn enable_interrupts() {
    super::mmio::write_32(GIC_DIST_CTRL, ENABLE_GIC_CTRL);
    super::mmio::write_32(GIC_CPU_PMR, UNMASK_ALL_INTERRUPTS);
    super::mmio::write_32(GIC_CPU_CTRL, ENABLE_GIC_CTRL);
}

#[unsafe(no_mangle)]
/// Function to enable the correct interrupt routing for UART interrupts
pub fn enable_uart_interrupts() {
    // Disable while changing values.
    let mut temp: u32;
    super::mmio::write_32(GIC_DIST_CTRL, 0x0);
    // Set UART interrupts to group 1.
    temp = super::mmio::read_32(GIC_DIST_IGROUPR_UART);
    super::mmio::write_32(GIC_DIST_IGROUPR_UART, temp | UART_ENABLE_GROUP_1);

    // Set UART interrupt to CPU 0
    temp = super::mmio::read_32(GIC_DIST_ITARGETSR_UART);
    temp = temp & MASK_UART_TARGET;
    temp = temp | UART_TARGET;
    super::mmio::write_32(GIC_DIST_ITARGETSR_UART, temp);

    // Set UART priority to 0 (highest, ok now as this is our only interrupt)
    temp = super::mmio::read_32(GIC_DIST_IPRIORITY_UART);
    temp = temp & MASK_UART_TARGET;
    super::mmio::write_32(GIC_DIST_IPRIORITY_UART, temp);

    // Set config
    temp = super::mmio::read_32(GIC_DIST_ICFGR_UART);
    super::mmio::write_32(GIC_DIST_ICFGR_UART, temp & UART_LEVEL_TRIGGERED_MASK);

    // Enable forwarding of the UART interrupt.
    super::mmio::write_32(GIC_DIST_ISENABLER_UART, UART_ENABLE_GROUP_1);
}

#[unsafe(no_mangle)]
pub fn direct_interrupts() {
    // TODO in future - make this into array of fn pointers.
    let mut interrupt_num: u32 = super::mmio::read_32(GIC_CPU_ACK);
    interrupt_num = interrupt_num & INTERRUPT_ID_MASK;
    match interrupt_num {
        153 => super::uart::determine_uart_interrupt(),
        _ => {
            super::uart::write_string_uart("Uh oh! Interrupt has fired and its not handled.");
            //super::uart::write_string_uart(interrupt_num as &str);
        }, // Change this later, or maybe not?
    }
}

pub fn clear_interrupt_and_return(interrupt_id: u32) {
    // Do this later
}