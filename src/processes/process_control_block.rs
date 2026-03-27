use alloc::string::ToString;

pub const KERNEL_PID: u16 = 0;
pub const FORK_RET_VAL: u64 = 0;
pub const STARTING_VIRT_ADDR: usize = 0x4000_0000;
pub const STACK_VIRT_ADDR: usize = 0x8000_0000;
pub static CURRENT_ID: crate::utils::mutex::SimpleMutex<u16> = crate::utils::mutex::SimpleMutex::new(1);

#[repr(C)]
pub struct ProcessControlBlock {
    context: *mut super::context::Context,
    priority: super::priority::Priority,
    state: ProcessState,
    pid: u16,
    tid: u16,
    file_descriptor_table: crate::fs::file_descriptor::FileDescriptorTable,
    next_virt_addr: u64,
    current_heap_increment: u64,
    l0_virt: *mut crate::memory::page_table::PageTable,
}

impl ProcessControlBlock {
    pub fn exec(priority: super::priority::Priority, args: alloc::vec::Vec<alloc::string::String>) -> Option<Self> {
        let mut id_guard = CURRENT_ID.lock();
        let new_id = *id_guard;

        // Init frame tracker
        let mut frame_tracker: crate::memory::frame_tracker::FrameTracker = crate::memory::frame_tracker::FrameTracker::new(new_id);

        // Init context (on kernel stack)
        let k_stack_phys = frame_tracker.alloc_cont(4)?;
        let kernel_stack = crate::memory::memory_map::k_phys_addr_to_virt_addr(k_stack_phys);

        let kernel_stack_offset = crate::memory::memory::PAGE_SIZE * 4;
        let context_ptr = unsafe {
            (kernel_stack.add(kernel_stack_offset) as *mut super::context::Context).sub(1)
        };

        unsafe {*context_ptr = super::context::Context::new()}

        let context = unsafe { &mut *context_ptr };

        // Init page tables
        let addr = frame_tracker.alloc()?;
        let l0_table_addr = crate::memory::memory_map::k_phys_addr_to_virt_addr(addr) as *mut crate::memory::page_table::PageTable;
        let val = ((new_id as u64) << 48) | addr as u64;
        context.set_ttbr0(val);
        let l0_table = unsafe { &mut *l0_table_addr };

        let mut code_tracker: crate::memory::frame_tracker::FrameTracker = crate::memory::frame_tracker::FrameTracker::new(new_id);

        // Load data
        let file_sys_guard = crate::fs::file_system::FILE_SYSTEM.lock();
        let file_sys = file_sys_guard.as_ref()?;
        let (fptr, size) = file_sys.get_ptr(args.get(0)?)?;
        crate::fs::file_system::copy_file_to_mem(fptr, &mut code_tracker)?;

        // Setup page tables
        let mut virt_addr = STARTING_VIRT_ADDR;

        context.set_pc(virt_addr as u64);
        for frame in code_tracker.frames_ref().into_iter().map(|frame| *frame as usize) {
            l0_table.map(virt_addr, frame, &mut frame_tracker, crate::memory::page_table::MappingType::READ_WRITE)?;
            virt_addr += crate::memory::memory::PAGE_SIZE;
        }

        // Check stack and code don't collide.
        if virt_addr >= STACK_VIRT_ADDR {
            return None;
        }

        // Set up stack and args
        let sp_phys = frame_tracker.alloc()?;
        l0_table.map(STACK_VIRT_ADDR, sp_phys as usize, &mut frame_tracker, crate::memory::page_table::MappingType::READ_WRITE)?;

        let sp_kernel = crate::memory::memory_map::k_phys_addr_to_virt_addr(sp_phys);

        let mut sp_offset = 4096;
        let mut argv_ptrs = alloc::vec::Vec::new();

        for arg in args.iter() {
            let bytes = arg.as_bytes();
            let len = bytes.len() + 1;
            sp_offset -= len;

            unsafe  {
                // Copy bytes.
                core::ptr::copy_nonoverlapping(bytes.as_ptr(), sp_kernel.add(sp_offset), bytes.len());
                // Add null terminator.
                sp_kernel.add(sp_offset + bytes.len()).write(0);
            }

            argv_ptrs.push(STACK_VIRT_ADDR + sp_offset);
        }

        // AArch64 requires 16-byte alignment.
        sp_offset -= sp_offset % 16;

        // Push argv array, ends with null.
        sp_offset -= (argv_ptrs.len() + 1) * 8;

        for (i, &user_string_addr) in argv_ptrs.iter().enumerate() {
            unsafe { (sp_kernel.add(sp_offset + (i*8)) as *mut usize).write(user_string_addr); }
        }

        unsafe { (sp_kernel.add(sp_offset + (argv_ptrs.len()*8)) as *mut usize).write(0); }

        // Argc
        context.set_x0(args.len() as u64);
        // Argv
        context.set_x1((STACK_VIRT_ADDR + sp_offset) as u64);
        context.set_sp_el0((STACK_VIRT_ADDR + sp_offset) as u64);

        *id_guard += 1;

        // Commit changes.
        frame_tracker.clear();
        code_tracker.clear();
        Some(Self {
            context: context_ptr,
            priority: priority,
            state: ProcessState::Ready,
            pid: new_id,
            tid: new_id,
            file_descriptor_table: crate::fs::file_descriptor::FileDescriptorTable::init(),
            next_virt_addr: virt_addr as u64,
            current_heap_increment: virt_addr as u64,
            l0_virt: l0_table_addr ,
        })
    }

    pub fn fork(&mut self, context: *mut super::context::Context) -> Option<ProcessControlBlock> {
        self.context = context;
        let mut id_guard = CURRENT_ID.lock();
        let new_id = *id_guard;
        
        let mut frame_tracker = crate::memory::frame_tracker::FrameTracker::new(new_id);

        let k_stack_phys = frame_tracker.alloc_cont(4)?;
        let kernel_stack = crate::memory::memory_map::k_phys_addr_to_virt_addr(k_stack_phys);

        let kernel_stack_offset = crate::memory::memory::PAGE_SIZE * 4;
        let new_context = unsafe {
            (kernel_stack.add(kernel_stack_offset) as *mut super::context::Context).sub(1)
        };

        unsafe { (*new_context) = (*self.context).clone(); }
        let new_context_ref = unsafe { &mut *new_context };
        // Forked process returns 0.
        new_context_ref.set_x0(FORK_RET_VAL);
        // Return forked process PID.
        unsafe { (*self.context).set_x0(new_id as u64) };

        // Setup page tables.
        let original_l0 = unsafe { &*(self.l0_virt as *mut crate::memory::page_table::PageTable)};
        let new_l0_phys = crate::memory::page_table::setup_page_table_el0(&mut frame_tracker)?;

        let new_l0_virt = unsafe { &mut *(crate::memory::memory_map::k_phys_addr_to_virt_addr(new_l0_phys as *mut u8) as *mut crate::memory::page_table::PageTable)};

        original_l0.clone_tables(new_l0_virt, &mut frame_tracker)?;
        unsafe { (*new_context).set_ttbr0(((new_id as u64) << 48) | new_l0_phys); }

        frame_tracker.clear();
        *id_guard += 1;
        Some (ProcessControlBlock {
            context: new_context, 
            priority: self.priority,
            state: ProcessState::Ready, 
            pid: new_id, 
            tid: new_id,
            file_descriptor_table: self.file_descriptor_table.clone(),
            next_virt_addr: self.next_virt_addr,
            current_heap_increment: self.current_heap_increment,
            l0_virt: new_l0_virt,
        })
    }

    /*pub fn thread(&self, thread_fn_start: *const u8, thread_args: *mut u8, new_tid: u32, sp_el0: u64, sp_el1: u64) -> ProcessControlBlock {
        let mut new_context = self.context.clone();
        unsafe {
            // Forked process returns 0.
            (*new_context).set_x0(thread_args as u64);
            // Return forked process PID.
            (*new_context).set_pc(thread_fn_start as u64);
        }
        // Setup new stack.

        ProcessControlBlock {
            context: new_context, 
            priority: self.priority,
            state: ProcessState::Ready, 
            pid: self.pid, 
            tid: new_tid,
        }
    }*/

    pub fn exit(&mut self) {
        // Clean up page tables, stacks, and any threads.
        let l0 = unsafe { &mut *(self.l0_virt as *mut crate::memory::page_table::PageTable)};
        l0.free_tables();
        crate::memory::memory::kfree_frame(crate::memory::memory_map::k_virt_addr_to_phys_addr(self.l0_virt as *mut u8), 1);
        self.state = ProcessState::Zombie
    }

    pub fn thread_join(&mut self) {

    }

    pub fn fork_join(&mut self) {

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

    pub fn mut_file_descriptor_table(&mut self) -> &mut crate::fs::file_descriptor::FileDescriptorTable {
        &mut self.file_descriptor_table
    }

    pub fn current_heap_increment(&self) -> u64 {
        self.current_heap_increment
    }

    pub fn set_current_heap_increment(&mut self, val: u64) {
        self.current_heap_increment = val;
    }

    pub fn next_virt_addr(&self) -> u64 {
        self.next_virt_addr
    }

    pub fn set_next_virt_addr(&mut self, val: u64) {
        self.next_virt_addr = val;
    }

    pub fn get_l0_table(&mut self) -> &mut crate::memory::page_table::PageTable {
        unsafe { &mut (*self.l0_virt) }
    }
}

pub enum ProcessState {
    Ready,
    Blocked,
    Running,
    Zombie
}