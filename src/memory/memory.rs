// Used for allocating physical pages of memory.
pub const PAGE_SIZE: usize = 4096;
pub const NUM_FRAMES: usize = super::memory_map::RAM_SIZE / PAGE_SIZE;
pub const FRAME_MAP_SIZE: usize = (NUM_FRAMES/ 8) as usize;
pub static MUTEXED_FRAME_MAP: crate::utils::mutex::SimpleMutex<super::page_frame_descriptor::FrameAllocator> = crate::utils::mutex::SimpleMutex::new(super::page_frame_descriptor::FrameAllocator::new());

#[unsafe(no_mangle)]
pub unsafe fn init_frames() {
    let kernel_end = super::memory_map::physical_kernel_end();
    let mut map  = MUTEXED_FRAME_MAP.lock();
    unsafe {
        let kernel_end_page = (kernel_end + (PAGE_SIZE - 1)) / PAGE_SIZE;
        for i in 0..kernel_end_page {
            map.alloc_frame(i, crate::processes::process::KERNEL_PID);
        }
    }
}

#[unsafe(no_mangle)]
pub fn kalloc_frame() -> Option<*mut u8> {
    let mut map = MUTEXED_FRAME_MAP.lock();

    let start_idx: usize = map.get_next_free_idx();

    for i in start_idx..NUM_FRAMES {
        if map.is_free(i) {
            map.alloc_frame(i, crate::processes::process::KERNEL_PID);
            map.set_next_free_idx((i+1) % NUM_FRAMES);
            return Some((i * PAGE_SIZE) as *mut u8)
        }
    }

    for i in 0..start_idx{
        if map.is_free(i) {
            map.alloc_frame(i, crate::processes::process::KERNEL_PID);
            map.set_next_free_idx((i+1) % NUM_FRAMES);
            return Some((i * PAGE_SIZE) as *mut u8)
        }
    }

    None
}

// Frees a frame.
pub fn kfree_frame(addr: *mut u8) {
    let idx = (addr as usize + PAGE_SIZE - 1) / PAGE_SIZE;
    let mut map = MUTEXED_FRAME_MAP.lock();
    map.free_frame(idx);
}