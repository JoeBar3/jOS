pub struct BitmapAllocator {
    frame_map: [u8; super::memory::FRAME_SIZE],
}

impl BitmapAllocator {
    pub fn new() -> Self {
        Self {
            frame_map: [0; super::memory::FRAME_SIZE]
        }
    }

    pub fn set_bit(&mut self, index: usize) {
        let byte = index / 8;
        let byte_offset = index % 8;
        self.frame_map[byte] |=  (1 << byte_offset);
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
}