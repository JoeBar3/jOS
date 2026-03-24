// TODO: Parse device tree to obtain this value.

pub const KERNEL_VIRTUAL_ADDRESS_BASE: usize = 0xFFFF_0000_0000_0000;

#[cfg(feature = "rpi4")]
pub const RAM_SIZE: usize = 0x8000_0000;

#[cfg(feature = "rpi5")]
pub const RAM_SIZE: usize = 0x2_0000_0000;

unsafe extern "C" {
    pub unsafe static kernel_end: u8;
}

pub fn physical_kernel_end() -> usize {
    let val: usize;
    unsafe {
        val = (core::ptr::addr_of!(kernel_end) as usize)- KERNEL_VIRTUAL_ADDRESS_BASE;
    }
    val
}

pub fn k_phys_addr_to_virt_addr(addr: *mut u8) -> *mut u8 {
    (addr as usize + KERNEL_VIRTUAL_ADDRESS_BASE) as *mut u8
}

pub fn k_virt_addr_to_phys_addr(addr: *mut u8) -> *mut u8 {
    (addr as usize - KERNEL_VIRTUAL_ADDRESS_BASE) as *mut u8
}