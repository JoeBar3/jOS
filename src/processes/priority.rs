#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Critical,
    RealTime,
    DataThroughput,
    System,
    User,
    Background,
    Idle,
}

impl Priority {
    pub fn from_usize(value: usize) -> Self {
        match value {
            0 => Priority::Critical,    // Replace these with your actual variants!
            1 => Priority::RealTime,
            2 => Priority::DataThroughput,
            3 => Priority::System,
            4 => Priority::User,
            5 => Priority::Background,
            6 => Priority::Idle,
            _ => Priority::default(),
        }
    }
}

impl core::default::Default for Priority {
    fn default() -> Self {
        Self::User
    }
}

pub const PriorityLen: usize = 7;