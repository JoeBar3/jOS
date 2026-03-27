const PTE_VALID: u64 = 1;
const PTE_TABLE: u64 = 1 << 1;
const PTE_NORMAL_MEM: u64 = 0 << 2;
const PTE_DEVICE_MEM: u64 = 1 << 2;
const PTE_RW: u64 = 1 << 6;
const PTE_RO: u64 = 3 << 6;
const PTE_AF: u64 = 1 << 10;
const PTE_nG: u64 = 1 << 11;
const PTE_PXN: u64 = 1 << 53;
const PTE_UXN: u64 = 1 << 54;

const PTE_WRITE_MASK: u64 = 0xFFFF_FFFF_FFFF_FF3F;
const PTE_ADDR_MASK: u64 = 0x0000_FFFF_FFFF_F000;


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

    pub fn get_addr(&self) -> u64 {
        self.0 & PTE_ADDR_MASK
    }

    pub fn get_up_attrs(&self) -> u64 {
        self.0 & 0xFFFC
    }

    // Simply puts the address in and declares entry as valid
    pub fn populate_table_entry_el0(&mut self, addr: u64) {
        let temp = 0 | addr | PTE_TABLE | PTE_VALID;
        self.0 = temp;
    }

    // Sets PXN, RO, Normal_mem, AF and nG
    pub fn populate_block_entry_el0(&mut self, addr: u64) {
        let temp = 0 | PTE_PXN | addr | PTE_nG | PTE_AF | PTE_RO | PTE_NORMAL_MEM | PTE_VALID;
        self.0 = temp;
    }

    pub fn populate_bottom_table_entry_el0_ro(&mut self, addr: u64) {
        let temp = 0 | PTE_PXN | addr | PTE_nG | PTE_AF | PTE_RO | PTE_NORMAL_MEM | PTE_TABLE | PTE_VALID;
        self.0 = temp;
    }

    pub fn populate_bottom_table_entry_el0_rw(&mut self, addr: u64) {
        let temp = 0 | PTE_PXN | addr | PTE_nG | PTE_AF | PTE_RW | PTE_NORMAL_MEM | PTE_TABLE | PTE_VALID;
        self.0 = temp;
    }

    pub fn set_block_entry_ro(&mut self) {
        let temp = self.0 & PTE_WRITE_MASK;
        self.0 = temp | PTE_RO;
    }

    pub fn set_block_entry_rw(&mut self) {
        let temp = self.0 & PTE_WRITE_MASK;
        self.0 = temp | PTE_RW;
    }

    pub fn set_address(&mut self, addr: u64) {
        self.0 &= !PTE_ADDR_MASK;
        self.0 |= addr;
    }

    pub fn entry_ro(&self) -> bool {
        (self.0 & !PTE_WRITE_MASK) == PTE_RO
    }

    pub fn valid(&self) -> bool {
        self.0 & PTE_VALID != 0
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

    pub fn get_entry(&mut self, index: usize) -> &mut PageTableEntry {
        &mut self.rows[index]
    }

    pub fn set_entry(&mut self, index: usize, val: PageTableEntry) {
        self.rows[index] = val;
    }

    pub fn map(&mut self, virt_addr: usize, phys_addr: usize, frame_tracker: &mut super::frame_tracker::FrameTracker, mapping_type: MappingType) -> Option<()> {
        let mut curr_table_ptr = self as *mut PageTable;
        
        for level in 0..3 {
            let entry = unsafe{ (*curr_table_ptr).get_entry(get_idx_from_addr(virt_addr, level)) };

            if !entry.valid() {
                // Create a new table, add this entry.
                let new_ptr = frame_tracker.alloc()?;
                let virt_ptr = super::memory_map::k_phys_addr_to_virt_addr(new_ptr);
                let virt_tab_ptr = virt_ptr as *mut PageTable;
                unsafe { *virt_tab_ptr = PageTable::new() }
                entry.populate_table_entry_el0(new_ptr as u64);
            }

            curr_table_ptr = super::memory_map::k_phys_addr_to_virt_addr(entry.get_addr() as *mut u8) as *mut PageTable;
        }

        let entry = unsafe{ (*curr_table_ptr).get_entry(get_idx_from_addr(virt_addr, 3)) };

        match mapping_type {
            MappingType::READ_ONLY => { entry.populate_bottom_table_entry_el0_ro(phys_addr as u64); },

            MappingType::READ_WRITE => { entry.populate_bottom_table_entry_el0_rw(phys_addr as u64); }
        }

        Some(())
    }

    pub fn unmap(&mut self, virt_addr: usize) -> Option<()> {
        let mut curr_table_ptr = self as *mut PageTable;
        
        for level in 0..3 {
            let entry = unsafe{ (*curr_table_ptr).get_entry(get_idx_from_addr(virt_addr, level)) };

            if !entry.valid() {
                return None;
            }

            curr_table_ptr = super::memory_map::k_phys_addr_to_virt_addr(entry.get_addr() as *mut u8) as *mut PageTable;
        }

        let entry = unsafe{ (*curr_table_ptr).get_entry(get_idx_from_addr(virt_addr, 3)) };

        let addr = entry.get_addr();

        super::memory::kfree_frame(addr as *mut u8, 1);

        Some(())
    
    }

    pub fn clone_tables(&self, page_table: &mut PageTable, frame_tracker: &mut super::frame_tracker::FrameTracker) -> Option<()> {
        self.clone_tables_helper(page_table, 0, frame_tracker)?;
        Some(())
    }

    fn clone_tables_helper(&self, page_table: *mut PageTable, level: usize, frame_tracker: &mut super::frame_tracker::FrameTracker) -> Option<()> {
        for i in 0..512 {
            let entry = self.rows[i];
            if !entry.valid() {
                continue;
            }

            unsafe {
                if level < 3 {
                    let new_tab_phys = frame_tracker.alloc()?;
                    let new_tab_virt = super::memory_map::k_phys_addr_to_virt_addr(new_tab_phys) as *mut PageTable;

                    *new_tab_virt = PageTable::new();

                    let next_tab = super::memory_map::k_phys_addr_to_virt_addr(entry.get_addr() as *mut u8) as *const PageTable;

                    (*next_tab).clone_tables_helper(new_tab_virt, level + 1, frame_tracker)?;

                    (*page_table).rows[i].populate_table_entry_el0(new_tab_phys as u64);
                } else {
                    let new_page_phys = frame_tracker.alloc()?;

                    let original_data_virt = super::memory_map::k_phys_addr_to_virt_addr(entry.get_addr() as *mut u8);
                    let new_data_virt = super::memory_map::k_phys_addr_to_virt_addr(new_page_phys);

                    core::ptr::copy_nonoverlapping(original_data_virt, new_data_virt, super::memory::PAGE_SIZE);

                    (*page_table).rows[i].populate_bottom_table_entry_el0_rw(new_page_phys as u64);
                }
            }
        }
        Some(())
    }

    pub fn free_tables(&mut self) {
        self.free_tables_helper(0);
    }

    fn free_tables_helper(&mut self, level: usize) {
        for i in 0..512 {
            let entry = self.rows[i];
            if !entry.valid() {
                continue;
            }

            unsafe {
                if level < 3 {
                    let next_tab = super::memory_map::k_phys_addr_to_virt_addr(entry.get_addr() as *mut u8) as *mut PageTable;

                    (*next_tab).free_tables_helper(level+1);

                    super::memory::kfree_frame(entry.get_addr() as *mut u8, 1);
                } else {
                    super::memory::kfree_frame(entry.get_addr() as *mut u8, 1);
                }
            }
        }
    }

}

pub fn get_idx_from_addr(virt_addr: usize, level: usize) -> usize {
    // Each table is 512 entries, requires 9 bits for indexing, addr from 
    let shift = 12 + (3 - level) * 9;
    ((virt_addr >> shift) & 0x1FF) as usize
}

pub fn setup_page_table_el0(frame_tracker: &mut super::frame_tracker::FrameTracker) -> Option<u64> {    
    let table_addr = frame_tracker.alloc()?;
    let virt_table_addr = super::memory_map::k_phys_addr_to_virt_addr(table_addr);
    let table = virt_table_addr as *mut PageTable;
    unsafe{
        *table = PageTable::new();
    }

    return Some(table_addr as u64);
}

pub enum MappingType {
    READ_ONLY,
    READ_WRITE,
}