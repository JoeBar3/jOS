use core::num;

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
            map.alloc_frame(i, crate::processes::process_control_block::KERNEL_PID);
        }
    }
}

#[unsafe(no_mangle)]
pub fn kalloc_frame(num_frames: usize, pid: u16) -> Option<*mut u8> {
    if num_frames == 0 || num_frames > NUM_FRAMES {
        return None;
    }
    let mut map = MUTEXED_FRAME_MAP.lock();

    let mut curr_idx: usize = map.get_next_free_idx();
    let mut frames_checked = 0;
    let mut contiguous_count = 0;

    while frames_checked < NUM_FRAMES {
        if map.is_free(curr_idx) {
            contiguous_count += 1;

            if contiguous_count == num_frames {
                let first_frame = curr_idx - num_frames + 1;

                for i in 0..num_frames{
                    map.alloc_frame(first_frame + i, pid);
                }
                map.set_next_free_idx((curr_idx + 1) % NUM_FRAMES);
                return Some((first_frame * PAGE_SIZE) as *mut u8)
            }
        } else {
            contiguous_count = 0;
        }
        curr_idx = (curr_idx + 1) % NUM_FRAMES;
        // Can't wrap round in this case.
        if (curr_idx == 0) {
            contiguous_count = 0;
        }
        frames_checked += 1;
    }

    None
}

// Frees a frame.
pub fn kfree_frame(addr: *mut u8, num_frames: usize) {
    // Probably should check alignment here at some point.
    let idx = (addr as usize + PAGE_SIZE - 1) / PAGE_SIZE;
    let mut map = MUTEXED_FRAME_MAP.lock();
    // Frames allocated won't wrap round so safe to emit the check here.
    for i in 0..num_frames {
        map.free_frame(idx + i);
    }
}