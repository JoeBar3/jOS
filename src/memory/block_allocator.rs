use crate::memory::memory::{PAGE_SIZE, kalloc_frame, kfree_frame};

pub struct BlockAllocator {
    cache : [*mut crate::utils::alloc_list_node::AllocListNode; BLOCK_SIZES.len()],
    current_page: [*mut u8; BLOCK_SIZES.len()], // One page for each block size, means we don't waste blocks.
    current_page_offset: [usize; BLOCK_SIZES.len()],
}

impl BlockAllocator {
    pub const fn new() -> Self {
        Self {
            cache: [core::ptr::null_mut(); BLOCK_SIZES.len()],
            current_page: [core::ptr::null_mut(); BLOCK_SIZES.len()],
            current_page_offset: [0; BLOCK_SIZES.len()]
        }
    }

    pub fn get_block(&mut self, index: usize) -> *mut u8 {
        let node = self.cache[index];
        if !node.is_null() {
            unsafe {
                self.cache[index] = (*node).get_next();
            }
            return node as *mut u8;
        }

        if self.current_page[index].is_null() || self.current_page_offset[index] == super::memory::PAGE_SIZE {
            let page = super::memory::kalloc_frame(1, crate::processes::process_control_block::KERNEL_PID);
            match page {
                Some(page_addr) => {self.current_page[index] = super::memory_map::k_phys_addr_to_virt_addr(page_addr);
                self.current_page_offset[index] = 0;},
                None => return core::ptr::null_mut()
            }
        }

        let addr = self.current_page[index] as usize + self.current_page_offset[index];
        self.current_page_offset[index] += BLOCK_SIZES[index];
        addr as *mut u8
    }

    pub fn return_block(&mut self, index: usize, addr: *mut u8) {
        let node_ptr = addr as *mut crate::utils::alloc_list_node::AllocListNode;

        let mut node = crate::utils::alloc_list_node::AllocListNode::new();
        node.set_next(self.cache[index]);

        unsafe {
            node_ptr.write(node);

        }
        self.cache[index] = node_ptr;
    }
}

const BLOCK_SIZES: &[usize] = &[8, 16, 32, 64, 128, 256, 512, 1024, 2048];

#[global_allocator]
pub static BLOCK_ALLOCATOR: crate::utils::mutex::SimpleMutex<BlockAllocator> = crate::utils::mutex::SimpleMutex::new(BlockAllocator::new());

unsafe impl core::alloc::GlobalAlloc for crate::utils::mutex::SimpleMutex<BlockAllocator>{
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        let amount= layout.size().max(layout.align());
        for i in 0..BLOCK_SIZES.len() {
            if BLOCK_SIZES[i] >= amount {
                return self.lock().get_block(i);
            }
        }
        let num_pages = (amount + super::memory::PAGE_SIZE - 1) / PAGE_SIZE;
        let res = kalloc_frame(num_pages, crate::processes::process_control_block::KERNEL_PID);
        match res {
            Some(addr) => return super::memory_map::k_phys_addr_to_virt_addr(addr),
            None => return core::ptr::null_mut()
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: core::alloc::Layout) {
        let amount= layout.size().max(layout.align());
        for i in 0..BLOCK_SIZES.len() {
            if BLOCK_SIZES[i] >= amount {
                self.lock().return_block(i, ptr);
                return;
            }
        }
        let num_pages = (amount + super::memory::PAGE_SIZE - 1) / PAGE_SIZE;
        kfree_frame(super::memory_map::k_virt_addr_to_phys_addr(ptr), num_pages);
    }
}