// This file contains implemented interrupt service routines.
// TODO - remeber to setup interrupt for timeout!!!!!!!

pub fn handle_uart_rx() {

}

pub fn handle_uart_tx() {
    if super::uart::is_tx_buffer_empty() {
        // If the buffer is empty, disable the interrupt and set it up when we put stuff in the buffer again.
        super::uart::disable_tx_interrupt();
    } else {
        // Otherwise we need to clear the buffer as much as we can.
        super::uart::clear_uart_tx_buffer();
    }
}