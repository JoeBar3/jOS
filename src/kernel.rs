#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

use alloc::string::ToString;

extern crate alloc;

core::arch::global_asm!(include_str!("boot.s"));
mod io;
mod utils;
mod memory;
mod processes;
mod fs;
mod traps;

const SHELL_PATH: &str = "/bin/shell";
const SHELL_PRIORITY: processes::priority::Priority = processes::priority::Priority::System;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn kernel_main() -> ! {
        io::uart::init_uart();
        io::uart::write_string_uart("Welcome to jOS!\n");

        io::uart::write_string_uart("Initialising memory...\n");
        unsafe { memory::memory::init_frames() };
        io::uart::write_string_uart("Memory successfully initialised.\n");
        
        let context: *mut processes::context::Context;
        // In braces so locks are dropped.
        {
            io::uart::write_string_uart("Initialising process table...\n");
            let mut process_table_guard = processes::process_table::PROCCESS_TABLE.lock();
            let process_table = &mut *process_table_guard;
            *process_table = Some(processes::process_table::ProcessTable::new());
            io::uart::write_string_uart("Process table successfully initialised.\n");

            io::uart::write_string_uart("Initialising scheduler...\n");
            let mut scheduler_guard = processes::scheduler::SCHEDULER.lock();
            let scheduler = &mut *scheduler_guard;
            *scheduler = Some(processes::scheduler::Scheduler::new());
            io::uart::write_string_uart("Scheduler successfully initialised.\n");

            {
                io::uart::write_string_uart("Initialising file system...\n");
                let mut filesystem_guard = fs::file_system::FILE_SYSTEM.lock();
                let filesystem = &mut *filesystem_guard;
                *filesystem_guard = Some(fs::file_system::FileSystem::init() );
                io::uart::write_string_uart("File system successfully initialised.\n");
            }

            // Load shell and drop into el0.
            io::uart::write_string_uart("Initialising shell process...\n");
            let mut shell_args: alloc::vec::Vec<alloc::string::String> = alloc::vec::Vec::new();
            shell_args.push(SHELL_PATH.to_string());
            let shell_pcb = processes::process_control_block::ProcessControlBlock::exec(SHELL_PRIORITY, shell_args).unwrap();
            io::uart::write_string_uart("Process successfully created.\n");

            let shell_pid = shell_pcb.pid();
            process_table.as_mut().unwrap().add_process(shell_pcb);
            scheduler.as_mut().unwrap().set_running_and_priority(shell_pid, SHELL_PRIORITY);
            io::uart::write_string_uart("Successfully scheduled process.\n");
            context = process_table.as_mut().unwrap().process_context(shell_pid);
        }

        io::timer::enable_timer_interrupts_gic();
        io::timer::set_timer_timeslice();
        //io::timer::enable_timer();
        io::interrupts::enable_interrupts();

        io::uart::write_string_uart("Entering user mode...\n");
        unsafe { enter_el0(context) };
}

pub unsafe fn enter_el0(context: *mut processes::context::Context) -> ! {
    // Setup our stack pointer, registers and then restore context.
    unsafe {
        core::arch::asm!("
        msr TTBR0_EL1, {ttbr0}
        mov sp, {stack}
        b restore_context_irq
        ",
        ttbr0 = in(reg) (*context).ttbr0(),
        stack = in(reg) context, 
        options(noreturn)
    );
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