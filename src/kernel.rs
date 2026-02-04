#![no_std]
#![no_main]

core::arch::global_asm!(include_str!("boot.s"));
mod io;
mod utils;

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    io::uart::init_uart();
    io::uart::write_string_uart("Hello world!\n");
    io::uart::setup_uart_interrupts();
    io::interrupts::enable_uart_interrupts();
    //io::interrupts::enable_interrupts();
    unsafe {
        enter_el0();
    }
}

pub unsafe fn enter_el0() -> ! {
    unsafe {
        core::arch::asm!("
        adr x0, _stack_end_el0
        msr SP_EL0, x0
        adr x0, el0_entry
        msr ELR_EL1, x0
        mov x0, 0x340
        msr SPSR_EL1, x0
        eret
        ", options(noreturn));
    }
}

#[unsafe(no_mangle)]
pub fn el0_entry() -> ! {
    // Simple demo that repeats so we can check interrupts etc.
    loop {
        let _temp: i32 = 1+1;
    }
}

pub fn halt() -> ! {
    unsafe {
        core::arch::asm!("wfi", options(noreturn))
    }
}

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> !{
    loop {}
}