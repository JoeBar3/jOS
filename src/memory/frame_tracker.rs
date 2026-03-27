// Use a struct to hold all addresses we have obtained, drop will dealloc the pages so if we can't obtain all the pages we want it can easily be freed.
// If all allocations are successful DON'T LET IT GET DROPPED, call _ first!

use crate::memory::memory::{kalloc_frame, kfree_frame};

pub struct FrameTracker {
    frames: alloc::vec::Vec<*mut u8>,
    pid: u16,
}

impl FrameTracker {
    pub const fn new(new_pid: u16) -> Self {
        Self {
            frames : alloc::vec::Vec::new(),
            pid : new_pid,
        }
    }

    pub fn alloc(&mut self) -> Option<*mut u8> {
        let frame_addr = kalloc_frame(1, self.pid)?;
        self.frames.push(frame_addr);
        Some(frame_addr)
    }

    pub fn alloc_cont(&mut self, num: usize) -> Option<*mut u8> {
        let frame_addr = kalloc_frame(num, self.pid)?;
        self.frames.push(frame_addr);
        Some(frame_addr)
    }

    pub fn clear(&mut self) {
        self.frames.clear();
    }

    pub fn frames_ref(&self) -> &alloc::vec::Vec<*mut u8> {
        &self.frames
    }
}

impl Drop for FrameTracker {
    fn drop(&mut self) {
        for frame in self.frames.iter() {
            kfree_frame(*frame, 1);
        }
    }
}