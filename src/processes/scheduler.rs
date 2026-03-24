pub static SCHEDULER: crate::utils::mutex::SimpleMutex<Option<Scheduler>> = crate::utils::mutex::SimpleMutex::new(None);

pub struct Scheduler {
    running: u16,
    running_priority: super::priority::Priority,
    ready: [alloc::collections::VecDeque<u16>; super::priority::PriorityLen],
    sleeping: alloc::collections::VecDeque<u16>,
    /*uart_blocked: alloc::collections::VecDeque<u16>,
    fs_blocked: alloc::collections::VecDeque<u16>,*/
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            running: 0, // Kernel because it will be initialised in kernel.
            running_priority : super::priority::Priority::Critical,
            ready: core::array::from_fn(|_| alloc::collections::VecDeque::new()),
            sleeping: alloc::collections::VecDeque::new(),
        }
    }

    /*
    This moves the current process into the appropriate ready queue.
     */
    pub fn current_to_ready(&mut self) {
        self.ready[self.running_priority as usize].push_back(self.running);
    }

    /*
    This moves the current process into the sleeping queue.
     */
    pub fn current_to_sleeping(&mut self) {
        self.sleeping.push_back(self.running);
    }

    /*
    This moves the current process into the sleeping queue.
    This returns the pid, as the caller will place it into the correct queue.
     */
    pub fn current_to_io_blocking(&self) -> u16 {
        self.running
    }

    /*
    Takes the current process and moves it to the ready queue if another process is waiting.
     */
    pub fn time_slice_update_running(&mut self) {
        let old_pid = self.running;
        let old_priority = self.running_priority;
        for (index, queue) in self.ready.iter_mut().enumerate() {
            if let Some(pid) = queue.pop_front() {
                self.running = pid;
                self.running_priority = super::priority::Priority::from_usize(index);
                return;
            }
        }
        // If no process, just keep the same process.

        if old_pid != self.running {
            self.ready[old_priority as usize].push_back(old_pid);
        }
    }

    pub fn add_process_to_queue(&mut self, pid: u16, priority: crate::processes::priority::Priority) {
        self.ready[priority as usize].push_back(pid);
    }

    pub fn get_running(&self) -> u16 {
        self.running
    }

    // USE OTHER FUNCTIONS NORMALLY, FOR OUT OF TIME SLICE SWITCHING
    pub fn set_running_and_priority(&mut self, pid: u16, priority: crate::processes::priority::Priority) {
        self.running = pid;
        self.running_priority = priority;
    }
}

// IMPORTANT TO-DO - move these queues to the specific drivers, running needs to be one for each core if adding multicore later, remember to implement mutex in the kernel