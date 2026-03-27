const FORK_FAIL: u64 = !0;

pub fn sys_exec(trap_frame: &mut super::trap_frame::TrapFrame) -> &mut super::trap_frame::TrapFrame {
    trap_frame
}

pub fn sys_exit(trap_frame: &mut super::trap_frame::TrapFrame) -> &mut super::trap_frame::TrapFrame{
    crate::io::uart::write_string_uart("PROCESS EXITED!");
    loop {}
    trap_frame
}

pub fn sys_get_pid(trap_frame: &mut super::trap_frame::TrapFrame) -> &mut super::trap_frame::TrapFrame {
    trap_frame
}

pub fn sys_fork(trap_frame: &mut super::trap_frame::TrapFrame) -> &mut super::trap_frame::TrapFrame {
    let mut scheduler_guard =crate::processes::scheduler::SCHEDULER.lock();
    let mut process_table_guard = crate::processes::process_table::PROCCESS_TABLE.lock();

    if let Some(scheduler) = &mut *scheduler_guard && let Some(process_table) = &mut *process_table_guard {
        let current_pid = scheduler.get_running();
        let current_pcb = process_table.process(current_pid);
        let fork = current_pcb.fork(trap_frame as *mut super::trap_frame::TrapFrame as *mut crate::processes::context::Context);
        match fork {
            Some (pcb) => {
                let fork_pid = pcb.pid();
                let priority = pcb.priority();
                process_table.add_process(pcb);
                scheduler.add_process_to_queue(fork_pid, priority);
            }
            None => {trap_frame.set_x0(FORK_FAIL); return trap_frame;}
        }

    } else {
        // -1 for error.
        trap_frame.set_x0(FORK_FAIL);
    }
    return trap_frame;
}

pub fn sys_yield(trap_frame: &mut super::trap_frame::TrapFrame) -> &mut super::trap_frame::TrapFrame {
    let mut scheduler_lock = crate::processes::scheduler::SCHEDULER.lock();
    let scheduler = scheduler_lock.as_mut().expect("Scheduler not initialised");

    let mut process_table_lock = crate::processes::process_table::PROCCESS_TABLE.lock();
    let process_table = process_table_lock.as_mut().expect("Process table not initialised");

    let mut current_pid = scheduler.get_running();
    let pcb = process_table.process(current_pid);

    let context_ptr = unsafe {trap_frame as *mut super::trap_frame::TrapFrame as *mut crate::processes::context::Context};
    
    pcb.update_context(context_ptr);

    scheduler.time_slice_update_running();

    current_pid = scheduler.get_running();

    unsafe {
       &mut *(process_table.process_context(current_pid) as *mut super::trap_frame::TrapFrame)}

}