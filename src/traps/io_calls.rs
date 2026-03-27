use alloc::string::ToString;

const READ_FAIL: u64 = !0;
const WRITE_FAIL: u64 = !0;

pub fn sys_read(trap_frame: &mut super::trap_frame::TrapFrame) -> &mut super::trap_frame::TrapFrame {
    let mut scheduler_guard =crate::processes::scheduler::SCHEDULER.lock();
    let mut process_table_guard = crate::processes::process_table::PROCCESS_TABLE.lock();

    if let Some(scheduler) = &mut *scheduler_guard && let Some(process_table) = &mut *process_table_guard {
        let current_pid = scheduler.get_running();
        let current_pcb = process_table.process(current_pid);
        let file_descriptor_table = current_pcb.mut_file_descriptor_table();
        let file_descriptor = file_descriptor_table.get_fd(trap_frame.x0() as usize);

        let ptr = trap_frame.x1() as *mut u8; 
        let num_bytes = trap_frame.x2() as usize;

        if num_bytes == 0 {
            trap_frame.set_x0(0);
            return trap_frame;
        }
        if (ptr as usize) < crate::processes::process_control_block::STARTING_VIRT_ADDR || (ptr as usize) + num_bytes > crate::processes::process_control_block::STACK_VIRT_ADDR {
            trap_frame.set_x0(READ_FAIL);
            return trap_frame;
        }

        if let Ok(fd) = file_descriptor {
            match *fd {
                crate::fs::file_descriptor::FileDescriptor::ConsoleIn => {
                    let buffer = unsafe { core::slice::from_raw_parts_mut(ptr, num_bytes)};

                    for i in 0..num_bytes {
                        let c = crate::io::uart::get_char_uart();
                        buffer[i] = c;
                    }
                    trap_frame.set_x0(num_bytes as u64);
                },
                crate::fs::file_descriptor::FileDescriptor::ConsoleOut | crate::fs::file_descriptor::FileDescriptor::ErrOut => {
                    trap_frame.set_x0(READ_FAIL);
                },
                crate::fs::file_descriptor::FileDescriptor::File { inode_id, offset } => {
                    trap_frame.set_x0(READ_FAIL);
                },
            }
        } else {
            trap_frame.set_x0(READ_FAIL);
        }
    } else {
        // -1 for error.
        trap_frame.set_x0(READ_FAIL);
    }
    trap_frame
}

#[unsafe(no_mangle)]
pub fn sys_write(trap_frame: &mut super::trap_frame::TrapFrame) -> &mut super::trap_frame::TrapFrame {
    let mut scheduler_guard =crate::processes::scheduler::SCHEDULER.lock();
    let mut process_table_guard = crate::processes::process_table::PROCCESS_TABLE.lock();

    if let Some(scheduler) = &mut *scheduler_guard && let Some(process_table) = &mut *process_table_guard {
        let current_pid = scheduler.get_running();
        let current_pcb = process_table.process(current_pid);
        let file_descriptor_table = current_pcb.mut_file_descriptor_table();
        let file_descriptor = file_descriptor_table.get_fd(trap_frame.x0() as usize);

        let ptr = trap_frame.x1() as *const u8; 
        let num_bytes = trap_frame.x2() as usize;

        if num_bytes == 0 {
            trap_frame.set_x0(0);
            return trap_frame;
        }
        if (ptr as usize) < crate::processes::process_control_block::STARTING_VIRT_ADDR || (ptr as usize) + num_bytes > crate::processes::process_control_block::STACK_VIRT_ADDR {
            trap_frame.set_x0(WRITE_FAIL);
            return trap_frame;
        }

        if let Ok(fd) = file_descriptor {
            match *fd {
                crate::fs::file_descriptor::FileDescriptor::ConsoleIn => {
                    trap_frame.set_x0(WRITE_FAIL);
                },
                crate::fs::file_descriptor::FileDescriptor::ConsoleOut | crate::fs::file_descriptor::FileDescriptor::ErrOut => {
                    let buffer = unsafe { core::slice::from_raw_parts(ptr, num_bytes)};

                    for byte in buffer {
                        while crate::io::uart::transmit_buf_full() {}
                        crate::io::uart::write_char_uart(*byte);
                    }
                    trap_frame.set_x0(num_bytes as u64);
                },
                crate::fs::file_descriptor::FileDescriptor::File { inode_id, offset } => {
                    trap_frame.set_x0(WRITE_FAIL);
                },
            }
        } else {
            trap_frame.set_x0(WRITE_FAIL);
        }
    } else {
        // -1 for error.
        trap_frame.set_x0(WRITE_FAIL);
    }
    trap_frame
}