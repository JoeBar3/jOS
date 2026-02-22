#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct PageTableEntry(pub u64);

#[repr(C, align(4096))]
pub struct PageTable {
    pub rows: [PageTableEntry; 512]
}

impl PageTable {
    pub const fn new() -> Self {
        Self {
            rows: [PageTableEntry(0); 512],
        }
    }
}