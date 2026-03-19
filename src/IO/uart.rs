/*
This file contains methods for communicating with the pi via UART.
 */

#[cfg(feature = "rpi4")]
const UART_BASE: u64 = 0xFFFF0000FE201000; // Physical: 0xFE201000

#[cfg(feature = "rpi5")]
const UART_BASE: u64 = 0xFFFF001F00030000; // Physical: 0x1F00030000

const UART_DATA: u64 = UART_BASE + 0x0;
const UART_FLAGS: u64 = UART_BASE + 0x18;
const UART_LINE_CTRL: u64 = UART_BASE + 0x2C;
const UART_CTRL: u64 = UART_BASE + 0x30;
const UART_INTERRUPT_FIFO_LEVEL: u64 = UART_BASE + 0x34;
const UART_INTERRUPT_MASK: u64 = UART_BASE + 0x38;
const UART_RAW_INTERRUPT: u64 = UART_BASE + 0x3C;


const UART_TRANSMIT_FULL: u32 = 0x20;
const UART_RECIEVE_EMPTY: u32 = 0x10;
const UART_BUSY: u32 = 0x8;
const UART_LR_CONFIG: u32 = 0x70;
const UART_CTRL_EN: u32 = 0x301;
const UART_INTERRUPT_FIFO_VAL: u32 = 0x20; //RX 7/8ths, TX 1/8th
const UART_INTERRUPT_MASK_VAL: u32 = 0x30; //0x7CF; // RX, TX en
const UART_DISABLE_TX_INTERRUPT: u32 = 0x7DF;

const GIC_DIST_IGROUPR_UART: u64 = super::interrupts::GIC_DIST_BASE_ADDR + 0x080 + (4 * (UART_INTERRUPT_ID as u64 / 32));
const GIC_DIST_ISENABLER_UART: u64 = super::interrupts::GIC_DIST_BASE_ADDR + 0x100 + (4 * (UART_INTERRUPT_ID as u64 / 32));
const GIC_DIST_IPRIORITY_UART: u64 = super::interrupts::GIC_DIST_BASE_ADDR + 0x400 + (4 * (UART_INTERRUPT_ID as u64 / 4));
const GIC_DIST_ITARGETSR_UART: u64 = super::interrupts::GIC_DIST_BASE_ADDR + 0x800 + (4 * (UART_INTERRUPT_ID as u64 / 4));
const GIC_DIST_ICFGR_UART: u64 = super::interrupts::GIC_DIST_BASE_ADDR + 0xC00 + (4 * (UART_INTERRUPT_ID as u64 / 16));

const UART_LEVEL_TRIGGERED_MASK: u32 = 0xFFF3FFFF;
const MASK_UART_TARGET: u32 = 0xFFFF00FF;
const UART_TARGET: u32 = 0x100;
const UART_ENABLE_GROUP_1: u32 = 1<<25;

const UART_INTERRUPT_ID: u32 = 153;

pub fn transmit_buf_full() -> bool {
    (super::mmio::read_32(UART_FLAGS) & UART_TRANSMIT_FULL) > 0
}

pub fn recieve_fifo_empty() -> bool {
    (super::mmio::read_32(UART_FLAGS) & UART_RECIEVE_EMPTY) > 0
}

pub fn uart_busy() -> bool {
    (super::mmio::read_32(UART_FLAGS) & UART_BUSY) > 0
}

fn write_char_uart(char: u8) {
    // Consider changing this behaviour, also add validation!
    super::mmio::write_32(UART_DATA, char as u32);
}

pub fn write_string_uart(string: &str) {
    // if the thing gets full buffer the rest of the input and worry about it at the interrupt.
    for char in string.chars() {
        while transmit_buf_full() {} 
        write_char_uart(char as u8)
    }
}

pub fn write_string_uart_el0_call(string: &str) {
    // if the thing gets full buffer the rest of the input and worry about it at the interrupt.
    for char in string.chars() {
        while transmit_buf_full() {}
        write_char_uart(char as u8);
    }
}

pub fn get_char_uart() -> u8 {
    while recieve_fifo_empty() {}
    super::mmio::read_32(UART_DATA) as u8
}

pub fn init_uart() {
    // Clear control register
    super::mmio::write_32(UART_CTRL, 0x0);
    // Wait for char to be transmitted
    while uart_busy() {}
    // Flush FIFO
    let mut line_reg: u32 = super::mmio::read_32(UART_LINE_CTRL);
    line_reg = line_reg & 0xFFEF;
    super::mmio::write_32(UART_LINE_CTRL, line_reg);
    line_reg = line_reg | UART_LR_CONFIG;
    super::mmio::write_32(UART_LINE_CTRL, line_reg);
    // Set up control register
    super::mmio::write_32(UART_CTRL, UART_CTRL_EN);
}

pub fn setup_uart_interrupts() {
    // Set the FIFO level for our interrupts - change this later.
    super::mmio::write_32(UART_INTERRUPT_FIFO_LEVEL, UART_INTERRUPT_FIFO_VAL);
    // Enable RX and TX interrupts
    super::mmio::write_32(UART_INTERRUPT_MASK, UART_INTERRUPT_MASK_VAL);
}

pub fn determine_uart_interrupt() {
    let interrupt_val: u32 = super::mmio::read_32(UART_RAW_INTERRUPT);
    // Do this more efficiently in the future probably.
    match interrupt_val {
        16 => super::isr::handle_uart_rx(),
        32 => super::isr::handle_uart_tx(),
        _ => super::uart::write_string_uart("Uh oh! Not a handled UART interrupt."),
    }
}

pub fn disable_tx_interrupt() {
    let mut temp: u32 = super::mmio::read_32(UART_INTERRUPT_MASK);
    temp = temp & UART_DISABLE_TX_INTERRUPT;
    super::mmio::write_32(UART_INTERRUPT_MASK, temp);
}

#[unsafe(no_mangle)]
/// Function to enable the correct interrupt routing for UART interrupts
pub fn enable_uart_interrupts_gic() {
    // Disable while changing values.
    let mut temp: u32;
    super::mmio::write_32(super::interrupts::GIC_DIST_CTRL, 0x0);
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