pub struct BitmapAllocator {
    frame_map: [u8; super::memory::FRAME_MAP_SIZE],
    next_free_idx: usize
}

impl BitmapAllocator {
    pub const fn new() -> Self {
        Self {
            frame_map: [0; super::memory::FRAME_MAP_SIZE],
            next_free_idx: 0
        }
    }

    pub fn set_bit(&mut self, index: usize) {
        let byte = index / 8;
        let byte_offset = index % 8;
        self.frame_map[byte] |=  1 << byte_offset;
    }

    pub fn clear_bit(&mut self, index: usize) {
        let byte = index / 8;
        let byte_offset = index % 8;
        self.frame_map[byte] &= !(1 << byte_offset);
    }

    pub fn get_bit(&mut self, index: usize) -> bool{
        let byte = index / 8;
        let byte_offset = index % 8;
        (1 << byte_offset) & self.frame_map[byte] != 0
    }

    pub fn get_next_free_idx(&self) -> usize {
        self.next_free_idx
    }

    pub fn set_next_free_idx(&mut self, idx: usize) {
        self.next_free_idx = idx;
    }
}