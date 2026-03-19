use crate::processes::process_control_block::ProcessControlBlock;

pub static PROCCESS_TABLE: crate::utils::mutex::SimpleMutex<Option<ProcessTable>> = crate::utils::mutex::SimpleMutex::new(None);

// Transparent because it won't have any extra struct overhead but I can wrap it nicely with helper methods.
#[repr(transparent)]
pub struct ProcessTable {
    // O(log n), fine performance wise, scalable, could make it fixed sized to get O(1) insert/removal.
    table: alloc::collections::btree_map::BTreeMap<u16, ProcessControlBlock>
}

impl ProcessTable {
    pub fn new() -> Self {
        Self { 
            table: alloc::collections::BTreeMap::new(),
        }
    }

    pub fn priority(&self, pid: u16) -> super::priority::Priority {
        // This will never be called on an invalid pid, it will only be called on values that exist in the queues and map, so 
        self.table.get(&pid).map(|pcb| pcb.priority()).unwrap_or(super::priority::Priority::Idle)
    }

    pub fn add_process(&mut self, pcb: super::process_control_block::ProcessControlBlock) {
        self.table.insert(pcb.pid(), pcb);
    }

    pub fn remove_process(&mut self, pid: u16) {
        self.table.remove(&pid);
    }

    pub fn process(&mut self, pid: u16) -> &mut super::process_control_block::ProcessControlBlock {
        self.table.get_mut(&pid).expect("Invalid pid")
    }

    pub fn process_context(&self, pid: u16) -> *mut super::context::Context {
        self.table.get(&pid).expect("Invalid pid").context()
    }
}