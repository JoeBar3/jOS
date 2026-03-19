pub const KERNEL_PID: u16 = 0;
pub const FORK_RET_VAL: u64 = 0;
pub static CURRENT_PID: crate::utils::mutex::SimpleMutex<u16> = crate::utils::mutex::SimpleMutex::new(1);
pub static CURRENT_TID: crate::utils::mutex::SimpleMutex<u32> = crate::utils::mutex::SimpleMutex::new(1);

#[repr(C)]
pub struct ProcessControlBlock {
    context: *mut super::context::Context,
    priority: super::priority::Priority,
    state: ProcessState,
    pid: u16,
    tid: u32,
    phys_sp_el0: u64,
    phys_sp_el1: u64
}

impl ProcessControlBlock {
    pub const fn new(new_priority: super::priority::Priority, new_pid: u16, new_tid: u32, sp_el0: u64, sp_el1: u64) -> Self {
        Self {
            context: core::ptr::null_mut(),// bug
            priority: new_priority, 
            state: ProcessState::Ready,
            pid: new_pid,
            tid: new_tid,
            phys_sp_el0: sp_el0,
            phys_sp_el1: sp_el1
        }
    }

    pub fn fork(&mut self, new_priority: super::priority::Priority, new_pid: u16, new_tid: u32, sp_el0: u64, sp_el1: u64) -> ProcessControlBlock {
        let mut newContext = self.context.clone();
        unsafe {
            // Forked process returns 0.
            (*newContext).set_x0(FORK_RET_VAL);
            // Return forked process PID.
            (*self.context).set_x0(new_pid as u64);
        }

        // Setup page tables.

        // Setup new stack.

        ProcessControlBlock {
            context: newContext, 
            priority: new_priority,
            state: ProcessState::Ready, 
            pid: new_pid, 
            tid: new_tid,
            phys_sp_el0: sp_el0,
            phys_sp_el1: sp_el1
        }
    }

    pub fn thread(&self, thread_fn_start: *const u8, thread_args: *mut u8, new_tid: u32, sp_el0: u64, sp_el1: u64) -> ProcessControlBlock {
        let mut newContext = self.context.clone();
        unsafe {
            // Forked process returns 0.
            (*newContext).set_x0(thread_args as u64);
            // Return forked process PID.
            (*newContext).set_pc(thread_fn_start as u64);
        }
        // Setup new stack.
        ProcessControlBlock {
            context: newContext, 
            priority: self.priority,
            state: ProcessState::Ready, 
            pid: self.pid, 
            tid: new_tid,
            phys_sp_el0: sp_el0,
            phys_sp_el1: sp_el1
        }
    }

    pub fn kill(&mut self) {
        // Clean up page tables, stacks, and any threads.
    }

    pub fn pid(&self) -> u16 {
        self.pid
    }

    pub fn priority(&self) -> super::priority::Priority {
        self.priority
    }

    pub fn update_context(&mut self, context: *mut super::context::Context) {
        self.context = context;
    }

    pub fn context(&self) -> *mut super::context::Context {
        self.context
    }
}

pub enum ProcessState {
    Ready,
    Blocked,
    Running,
    Zombie
}