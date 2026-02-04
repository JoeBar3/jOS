/*
This file contains methods for communicating with the pi via UART.
 */

use crate::utils;

// Remember different addresses for emu and hw!!!!
const UART_BASE: u64 = 0xFE201000; //0x1F00030000 - Pi 5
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

static mut RX_BUFFER: utils::uart_buffer::UartBuffer<256> = utils::uart_buffer::UartBuffer::new();

static mut TX_BUFFER: utils::uart_buffer::UartBuffer<256> = utils::uart_buffer::UartBuffer::new();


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
    let mut buf_full: bool = false;
    for char in string.chars() {
        if transmit_buf_full() {
        // Safe to do because this will be executed in EL1 with interrupts disabled.
            buf_full = true;
        } 
        if buf_full {
            unsafe {
                (*core::ptr::addr_of_mut!(TX_BUFFER)).insert(char as u8);
            }
        } else {
            write_char_uart(char as u8)
        }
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

pub fn clear_uart_tx_buffer() {
    unsafe {
        while let Some(char) = TX_BUFFER.get().pop() {
            if transmit_buf_full() {
                break;
            }
            write_char_uart(char);
        }
    }
}

pub fn is_rx_buffer_full() -> bool {
    unsafe {
        RX_BUFFER.get().isFull();
    }
}

pub fn is_rx_buffer_empty() -> bool {
    unsafe {
        RX_BUFFER.get().isEmpty()
    }
}

pub fn is_tx_buffer_full() -> bool {
    unsafe {
        TX_BUFFER.get().isFull()
    }
}

pub fn is_tx_buffer_empty() -> bool {
    unsafe {
        TX_BUFFER.get().isEmpty()
    }
}