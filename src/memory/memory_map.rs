// TODO: Parse device tree to obtain this value.

#[cfg(feature = "rpi4")]
const RAM_SIZE: u64 = 0x8000_0000;

#[cfg(feature = "rpi5")]
const RAM_SIZE: u64 = 0x2_0000_0000;

extern "C" {
    pub static kernel_end: u8;
}