#[derive(Copy, Clone)]
pub struct CircularQueue<T, const N: usize> {
    data: [T; N],
    len: usize,
    front_idx: usize,
    back_idx: usize,
}

impl<T : Copy + Default , const N: usize> CircularQueue<T,N> {
    pub const fn new(default: T) -> Self {
        Self {
            data: [default; N],
            len: 0,
            front_idx: 0,
            back_idx: 0,
        }
    }

    pub fn insert(&mut self, element: T) -> bool {
        if self.len == N {
            return false;
        }
        self.data[self.back_idx] = element;
        self.len += 1;
        if self.back_idx == N-1{
            self.back_idx = 0
        } else {
            self.back_idx += 1;
        }
        return true;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let temp: T = self.data[self.front_idx];
        if self.front_idx == N-1 {
            self.front_idx = 0
        } else {
            self.front_idx += 1;
        }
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