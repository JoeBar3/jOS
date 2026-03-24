// Leaving out reference counting, too complex for now.
#[derive(Clone, Copy)]
pub enum FrameState {
    Free,
    Used {
        owner_pid: u16,
        ref_count: u16,
    }
}

#[derive(Clone, Copy)]
pub struct FrameDescriptor {
    state: FrameState
}

impl FrameDescriptor {
    pub const fn new() -> Self {
        Self {
            state: FrameState::Free
        }
    }

    pub fn is_free(&self) -> bool {
        matches!(self.state, FrameState::Free)
    }

    pub fn allocate(&mut self, pid: u16) {
        self.state = FrameState::Used{ 
            owner_pid: pid,
            ref_count: 1
        };
    }

    pub fn free(&mut self) {
        self.state = FrameState::Free;
    }

    pub fn get_pid(&self) -> Option<u16> {
        match self.state {
            FrameState::Used { owner_pid, ref_count: _ } => Some(owner_pid),
            _ => None
        }
    }
}

pub struct FrameAllocator {
    frame_map: [FrameDescriptor; super::memory::NUM_FRAMES],
    next_free_idx: usize,
}

impl FrameAllocator {
    pub const fn new() -> Self {
        Self {
            frame_map: [FrameDescriptor::new(); super::memory::NUM_FRAMES],
            next_free_idx: 0
        }
    }

    pub fn alloc_frame(&mut self, index: usize, pid: u16) {
        self.frame_map[index].allocate(pid);
    }

    pub fn free_frame(&mut self, index: usize) {
        self.frame_map[index].free();
    }

    pub fn is_free(&mut self, index: usize) -> bool{
        self.frame_map[index].is_free()
    }

    pub fn get_pid(&mut self, index: usize) -> Option<u16> {
        self.frame_map[index].get_pid()
    }

    pub fn get_next_free_idx(&self) -> usize {
        self.next_free_idx
    }

    pub fn set_next_free_idx(&mut self, idx: usize) {
        self.next_free_idx = idx;
    }
}