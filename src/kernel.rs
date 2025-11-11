#![no_std]
#![no_main]

core::arch::global_asm!(include_str!("boot.s"));
mod io;

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    io::uart::init_uart();
    io::uart::write_string_uart("Hello world!\n");
    loop {io::uart::write_char_uart(io::uart::get_char_uart());}
}

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> !{
    loop {}
}