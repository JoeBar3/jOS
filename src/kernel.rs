#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

extern crate alloc;

core::arch::global_asm!(include_str!("boot.s"));
mod io;
mod utils;
mod memory;
mod processes;
mod fs;
mod syscalls;
mod traps;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn kernel_main() -> ! {
    unsafe {
        io::uart::init_uart();
        io::uart::write_string_uart("Hello world!\n");
        let mut buf: [u8; 20] = [0; 20];
        let temp: &str = utils::string_utils::convert_to_string(&memory::memory_map::kernel_end as *const u8 as u64, &mut buf);
        io::uart::write_string_uart(temp);
        io::uart::write_string_uart("\n");
        let physical_kernel_end = memory::memory_map::physical_kernel_end();
        let mut buf: [u8; 20] = [0; 20];
        let temp: &str = utils::string_utils::convert_to_string(physical_kernel_end as u64, &mut buf);
        io::uart::write_string_uart(temp);
        io::uart::write_string_uart("\n");
        memory::memory::init_frames();
        /*loop {
            let page = memory::memory::kalloc_frame(2, processes::process::KERNEL_PID);
            match page {
                Some (addr) => {
                    let mut buf: [u8; 20] = [0; 20];
                    let temp: &str = utils::string_utils::convert_to_string(addr as u64, &mut buf);
                    io::uart::write_string_uart(temp);
                    io::uart::write_string_uart("\n");
                }
                None => {
                    io::uart::write_string_uart("Not enough memory.\n");
                    break;
                }
            }
        }
       memory::memory::kfree_frame(4096 as *mut u8, 1);
        let page = memory::memory::kalloc_frame(1, processes::process::KERNEL_PID);
        match page {
            Some (addr) => {
                let mut buf: [u8; 20] = [0; 20];
                let temp: &str = utils::string_utils::convert_to_string(addr as u64, &mut buf);
                io::uart::write_string_uart(temp);
                io::uart::write_string_uart("\n");
            }
            None => {
                io::uart::write_string_uart("Free failed!");
            }
        }*/
        let x = alloc::boxed::Box::new(42);
        let addr1 = &*x as *const i32 as usize;
        drop(x); // return_block called here

        let y = alloc::boxed::Box::new(100);
        let addr2 = &*y as *const i32 as usize;
    
        if addr1 == addr2 {
            io::uart::write_string_uart("Cache success");
        }

        let _a = alloc::boxed::Box::new(1u8);      // 1-byte alignment
        let _b = alloc::boxed::Box::new(1u128);    // 16-byte alignment
        let _c = alloc::boxed::Box::new([0u64; 4]); // 8-byte alignment, 32-byte size
        io::uart::write_string_uart("Align success");

        let mut v = alloc::vec::Vec::new();
        for i in 0..500 {
            v.push(i);
        }
        // Verify sum to ensure data wasn't corrupted by overlapping blocks
        let sum: usize = v.iter().sum();
        assert_eq!(sum, (0..500).sum());
        io::uart::write_string_uart("Big alloc success");

        //io::uart::setup_uart_interrupts();
        //io::interrupts::enable_uart_interrupts();
        //io::interrupts::enable_interrupts();
        //enter_el0();
        endless_loop();
    }
}

pub unsafe fn enter_el0() -> ! {
    unsafe {
        //adrp x0, _stack_end_el0
        //add x0, x0, #:lo12:_stack_end_el0
        //msr SP_EL0, x0
        core::arch::asm!("
        adr x0, el0_entry
        msr ELR_EL1, x0
        mov x0, 0x340
        msr SPSR_EL1, x0
        eret
        ", options(noreturn));
    }
}

pub unsafe fn endless_loop() -> ! {
    loop {}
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
    io::uart::write_string_uart("Panic!");
    loop {}
}

#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    panic!("Alloc error")
}