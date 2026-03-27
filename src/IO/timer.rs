/*
This file provides methods for interacting with the ARM generic timer,
this is a per core time built into the architecture and so must be accessed
through assembly.
*/

use crate::processes::{process_table::PROCCESS_TABLE, scheduler::SCHEDULER};

const GIC_DIST_IGROUPR_TIMER: u64 = super::interrupts::GIC_DIST_BASE_ADDR + 0x080 + (4 * (TIMER_INTERRUPT_ID as u64 / 32));
const GIC_DIST_ISENABLER_TIMER: u64 = super::interrupts::GIC_DIST_BASE_ADDR + 0x100 + (4 * (TIMER_INTERRUPT_ID as u64 / 32));
const GIC_DIST_IPRIORITY_TIMER: u64 = super::interrupts::GIC_DIST_BASE_ADDR + 0x400 + (4 * (TIMER_INTERRUPT_ID as u64 / 4));
const GIC_DIST_ICFGR_TIMER: u64 = super::interrupts::GIC_DIST_BASE_ADDR + 0xC00 + (4 * (TIMER_INTERRUPT_ID as u64 / 16));

const TIMER_LEVEL_TRIGGERED_MASK: u32 = 0xCFFFFFFF;
const MASK_TIMER_PRIORITY: u32 = 0xFF00FFFF;
const TIMER_PRIORITY: u32 = 0x100000;
const TIMER_ENABLE_GROUP_1: u32 = 1<<30;

const TIMER_INTERRUPT_ID: u32 = 30;

#[unsafe(no_mangle)]
/// Function to enable the correct interrupt routing for TIMER interrupts
pub fn enable_timer_interrupts_gic() {
    // Disable while changing values.
    let mut temp: u32;
    super::mmio::write_32(super::interrupts::GIC_DIST_CTRL, 0x0);

    // Set TIMER interrupts to group 1.
    temp = super::mmio::read_32(GIC_DIST_IGROUPR_TIMER);
    super::mmio::write_32(GIC_DIST_IGROUPR_TIMER, temp | TIMER_ENABLE_GROUP_1);

    // Don't need target as this is per core

    // Set TIMER priority to 0 (highest, ok now as this is our only interrupt)
    temp = super::mmio::read_32(GIC_DIST_IPRIORITY_TIMER);
    temp = temp & MASK_TIMER_PRIORITY;
    temp = temp | TIMER_PRIORITY;
    super::mmio::write_32(GIC_DIST_IPRIORITY_TIMER, temp);

    // Set config
    temp = super::mmio::read_32(GIC_DIST_ICFGR_TIMER);
    super::mmio::write_32(GIC_DIST_ICFGR_TIMER, temp & TIMER_LEVEL_TRIGGERED_MASK);

    // Enable forwarding of the TIMER interrupt.
    super::mmio::write_32(GIC_DIST_ISENABLER_TIMER, TIMER_ENABLE_GROUP_1);

    super::mmio::write_32(super::interrupts::GIC_DIST_BASE_ADDR + 0x280, 1 << 30);
}

// TRY AND GET THIS VAL AS A RUST CONST!
pub fn set_timer_timeslice() {
    unsafe{
        // 50ms (1/20th)
        core::arch::asm!("
        mrs x9, CNTFRQ_EL0
        mov x10, #20
        udiv x9, x9, x10
        msr CNTP_TVAL_EL0, x9
        ",
        out("x9") _,
        out("x10") _,
    );
    }
}

pub fn enable_timer() {
    unsafe{
        core::arch::asm!("
        mov x9, #1
        msr CNTP_CTL_EL0, x9
        ",
        out("x9") _,
    );
    }
}

pub fn handle_context_switch(context: *mut crate::processes::context::Context) -> *mut crate::processes::context::Context {
    // No need to flush TLB, TLB entries contain ASID.
    let mut scheduler_lock = SCHEDULER.lock();
    let scheduler = scheduler_lock.as_mut().expect("Scheduler not initialised");

    let mut process_table_lock = PROCCESS_TABLE.lock();
    let process_table = process_table_lock.as_mut().expect("Process table not initialised");

    let mut current_pid = scheduler.get_running();
    let pcb = process_table.process(current_pid);
    
    pcb.update_context(context);

    scheduler.time_slice_update_running();

    current_pid = scheduler.get_running();

    set_timer_timeslice();

    process_table.process_context(current_pid)

}