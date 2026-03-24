// Points to the actual file data.
pub struct Inode {
    pub data_ptr: &'static [u8],
    pub permission: super::permissions::Permission,
}

impl Inode {
    pub const fn new(new_data_ptr: &'static [u8], new_size: usize, perm: super::permissions::Permission) -> Self {
        Self { 
            data_ptr: new_data_ptr,
            permission: perm,
        }
    }

    pub fn data_ptr(&self) -> &'static [u8] {
        self.data_ptr
    }

    pub fn size(&self) -> usize {
        self.data_ptr.len()
    }

    pub fn perm(&self) -> super::permissions::Permission {
        self.permission
    }
}