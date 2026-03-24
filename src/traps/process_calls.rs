pub fn sys_exec(trap_frame: &mut super::trap_frame::TrapFrame) {

}

pub fn sys_exit(trap_frame: &mut super::trap_frame::TrapFrame) {
    crate::io::uart::write_string_uart("PROCESS EXITED!");
    loop {}
}

pub fn sys_get_pid(trap_frame: &mut super::trap_frame::TrapFrame) {
    
}