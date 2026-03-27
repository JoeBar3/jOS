/*
This file contains methods for setting up interrupts.
 */

#[cfg(feature = "rpi4")]
const GIC_BASE_ADDR: u64 = 0xFFFF0000FF840000; // Physical: 0xFF840000.

#[cfg(feature = "rpi5")]
const GIC_BASE_ADDR: u64 = 0xFFFF00107FFF8000; // Physical: 0x107FFF8000.

pub const GIC_DIST_BASE_ADDR: u64 = GIC_BASE_ADDR + 0x1000;
pub const GIC_DIST_CTRL: u64 = GIC_DIST_BASE_ADDR + 0x0;
pub const GIC_CPU_BASE_ADDR: u64 = GIC_BASE_ADDR + 0x2000;
pub const GIC_CPU_CTRL: u64 = GIC_CPU_BASE_ADDR + 0x0;
pub const GIC_CPU_PMR: u64 = GIC_CPU_BASE_ADDR + 0x4;
pub const GIC_CPU_ACK: u64 = GIC_CPU_BASE_ADDR + 0xC;
pub const GIC_CPU_END: u64 = GIC_CPU_BASE_ADDR + 0x10;

pub const ENABLE_GIC_CTRL: u32 = 0x3;
const UNMASK_ALL_INTERRUPTS: u32 = 0xFF;
const INTERRUPT_ID_MASK: u32 = 0x3FF; // Ignoring CPUID, because we are only using 1 core.

/// Function to enable the interrupts required by this operating system architecturally
pub fn enable_interrupts() {
    super::mmio::write_32(GIC_DIST_CTRL, ENABLE_GIC_CTRL);
    super::mmio::write_32(GIC_CPU_PMR, UNMASK_ALL_INTERRUPTS);
    super::mmio::write_32(GIC_CPU_CTRL, ENABLE_GIC_CTRL);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn direct_interrupts(mut context: *mut crate::processes::context::Context) -> *mut crate::processes::context::Context {
    // TODO in future - make this into array of fn pointers.
    let mut interrupt_num: u32 = super::mmio::read_32(GIC_CPU_ACK);
    interrupt_num = interrupt_num & INTERRUPT_ID_MASK;
    match interrupt_num {
        30 => context = super::timer::handle_context_switch(context),
        153 => super::uart::determine_uart_interrupt(),
        _ => {
            super::uart::write_string_uart("Uh oh! Interrupt has fired and its not handled.");
            //super::uart::write_string_uart(interrupt_num as &str);
        },
    }

    // Clear interrupt in GIC.
    super::mmio::write_32(GIC_CPU_END, interrupt_num);

    context
}