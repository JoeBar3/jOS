/*
This file contains methods for interacting with memory-mapped IO.
*/

pub fn write_32(addr: u64, val: u32) {
    unsafe {core::ptr::write_volatile(addr as *mut u32, val)}
}

pub fn read_32(addr: u64) -> u32 {
    unsafe {core::ptr::read_volatile(addr as *const u32)}
}