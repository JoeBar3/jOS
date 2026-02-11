// Used for allocating physical pages of memory.
pub const PAGE_SIZE: u64 = 4096;
pub const FRAME_SIZE: usize = ((super::memory_map::RAM_SIZE / PAGE_SIZE) / 8) as usize;
pub static MUTEXED_FRAME_MAP: utils::mutex::SimpleMutex<super::bitmap_allocator::BitmapAllocator> = utils::mutex::SimpleMutex::new(super::bitmap_allocator::BitmapAllocator::new());

pub fn init_frames() {

}

/*pub fn kalloc_frame() -> *const u64 {

}*/

pub fn kfree_frame() {

}