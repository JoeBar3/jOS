// TODO: Parse device tree to obtain this value.

#[cfg(feature = "rpi4")]
pub const RAM_SIZE: usize = 0x8000_0000;

#[cfg(feature = "rpi5")]
pub const RAM_SIZE: usize = 0x2_0000_0000;

unsafe extern "C" {
    pub unsafe static kernel_end: u8;
}