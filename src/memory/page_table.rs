

#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct PageTableEntry(u64);

// 4KB granule 48-bit address.
impl PageTableEntry {
    pub const fn new() -> Self {
        Self(0)
    }

    pub fn invalidate(&mut self) {
        self.0 &= 0;
    }

    pub fn create_valid_entry(&mut self, up_attrs:u64, addr: u64, lower_attrs:u64) {

    }

    pub fn get_addr(&self) -> u64 {
        self.0 & 0x0000_FFFF_FFFF_F000
    }

    pub fn get_up_attrs(&self) -> u64 {
        self.0 & 0xFFFC
    }

    pub fn top_level_table_first_row_user(&mut self) {
         
    }

}

#[repr(C, align(4096))]
pub struct PageTable {
    rows: [PageTableEntry; 512]
}

impl PageTable {
    pub const fn new() -> Self {
        Self {
            rows: [PageTableEntry(0); 512],
        }
    }

    // Top level table for user mode
    pub fn top_level_table(&mut self) {
        //rows[0] = ;
    }
}