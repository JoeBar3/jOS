// Points to the actual file data.
pub struct Inode {
    pub data_ptr: &'static [u8],
    pub size: usize,
}

impl Inode {
    pub const fn new(new_data_ptr: &'static [u8], new_size: usize) -> Self {
        Self { 
            data_ptr: new_data_ptr,
            size: new_size
        }
    }

    pub fn data_ptr(&self) -> &'static [u8] {
        self.data_ptr
    }

    pub fn size(&self) -> usize {
        self.size
    }
}