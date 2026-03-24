use alloc::{borrow::ToOwned, string::ToString};

const EC_MASK: u64 = 0xFC00_0000;
const EC_SVC_AARCH64: u64 = 0x5100_0000;

type SyscallFn = fn(trap_frame: &mut super::trap_frame::TrapFrame);

static CALL_VEC: &[SyscallFn] = &[super::io_calls::sys_read, super::io_calls::sys_write, super::process_calls::sys_exec, super::process_calls::sys_exit, super::process_calls::sys_get_pid];

#[unsafe(no_mangle)]
pub unsafe extern "C" fn direct_sync_trap(trap_frame: *mut super::trap_frame::TrapFrame) -> *mut super::trap_frame::TrapFrame {
    let ec: u64;
    let call_num: usize;
    let frame: &mut super::trap_frame::TrapFrame;
    unsafe {
        ec = (*trap_frame).esr() & EC_MASK;
        call_num = (*trap_frame).x8() as usize;
        frame = &mut (*trap_frame);
    }
    match ec {
        EC_SVC_AARCH64 => {
            if let Some(method) = CALL_VEC.get(call_num) {
                method(frame);
            } else {
                crate::io::uart::write_string_uart("Invalid syscall num");
                // VERY IMPORTANT DO NOT LEAVE LIKE THIS ABORT PROGRAM INSTEAD.
                panic!("Invalid syscall");
            }
        }
        _ => {
            let mut err_msg = "Error: unhandled trap\nEC: ".to_owned() + &ec.to_string();
            crate::io::uart::write_string_uart(&err_msg);
            panic!("Unhandled trap");
    }
    }

    trap_frame
}