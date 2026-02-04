// This file contains implemented interrupt service routines.
// TODO - remeber to setup interrupt for timeout!!!!!!!

pub fn handle_uart_rx() {

}

pub fn handle_uart_tx() {
    super::uart::disable_tx_interrupt();
}