pub struct StaticStack<T: Default + Copy, const N: usize> {
    data: [T; N],
    len: usize,
    top: usize,
}

impl<T: Default + Copy, const N: usize> StaticStack<T,N> {
    pub const fn new(default: T) -> Self {
        Self {
            data: [default; N],
            len: 0,
            top: 0,
        }
    }

    pub fn push(&mut self, element: T) -> bool {
        if self.len == N {
            return false;
        }
        self.data[self.top] = element;
        self.top += 1;
        self.len += 1;
        return true;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.top -= 1;
        let temp: T = self.data[self.top];
        self.len -= 1;
        Some(temp)
    }

    pub fn is_full(&mut self) -> bool {
        self.len == N
    }

    pub fn is_empty(&mut self) -> bool {
        self.len == 0
    }
}