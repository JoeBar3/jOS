#[derive(Default, Clone, Copy)]
#[repr(C)]
pub struct TrapFrame {
    x0: u64,
    x1: u64,
    x2: u64,
    x3: u64,
    x4: u64,
    x5: u64,
    x6: u64,
    x7: u64,
    x8: u64,
    x9: u64,
    x10: u64,
    x11: u64,
    x12: u64,
    x13: u64,
    x14: u64,
    x15: u64,
    x16: u64,
    x17: u64,
    x18: u64,
    x19: u64,
    x20: u64,
    x21: u64,
    x22: u64,
    x23: u64,
    x24: u64,
    x25: u64,
    x26: u64,
    x27: u64,
    x28: u64,
    x29: u64,
    x30: u64,
    sp_el0: u64,
    pc: u64,
    ttbr0: u64,
    spsr: u64,
    esr: u64,
    far: u64,
    _padding: u64, // Here for 16-byte alignment
}

impl TrapFrame {
    pub const fn new() -> Self {
        Self { 
            x0: 0,
            x1: 0, 
            x2: 0, 
            x3: 0, 
            x4: 0, 
            x5: 0, 
            x6: 0, 
            x7: 0, 
            x8: 0, 
            x9: 0, 
            x10: 0, 
            x11: 0, 
            x12: 0, 
            x13: 0, 
            x14: 0, 
            x15: 0, 
            x16: 0, 
            x17: 0, 
            x18: 0, 
            x19: 0, 
            x20: 0, 
            x21: 0, 
            x22: 0, 
            x23: 0, 
            x24: 0, 
            x25: 0, 
            x26: 0, 
            x27: 0, 
            x28: 0, 
            x29: 0, 
            x30: 0, 
            sp_el0: 0, 
            pc: 0, 
            ttbr0: 0,
            spsr: 0,
            esr: 0,
            far: 0,
            _padding: 0
        }
    }

    pub fn set_x0(&mut self, val: u64) {
        self.x0 = val;
    }

    pub fn increment_pc(&mut self) {
        self.pc += 8; // 1 word
    }

    pub fn esr(&self) -> u64 {
        self.esr
    }

    pub fn far(&self) -> u64 {
        self.far
    }

    pub fn x0(&self) -> u64 {
        self.x0
    }

    pub fn x1(&self) -> u64 {
        self.x1
    }

    pub fn x2(&self) -> u64 {
        self.x2
    }

    pub fn x8(&self) -> u64 {
        self.x8
    }


}