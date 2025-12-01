#[derive(Copy, Clone)]
pub struct CicularQueue<T, const N: usize> {
    data: [T; N],
    len: usize,
    front: *mut T,
    back: *mut T,
}

impl<T, const N: usize> CicularQueue<T,N> {
    pub fn new() -> Self {
        Self {
            data: [0; N],
            len: 0,
            front_idx: usize,
            back_idx: usize,
        }
    }

    pub fn insert(&mut self, element: T) -> bool {
        if (len == N) {
            return false;
        }
        len += 1;
        if (back_idx == N-1){
            back_idx = 0
        } else {
            back_idx += 1;
        }
        data[back_idx] = element;
        return true;
    }

    pub fn pop(&mut self) -> Option<T> {
        if (len == 0) {
            return None;
        }
        let temp: T = data[front_idx];
        if (front_idx == N-1) {
            front_idx = 0
        } else {
            front_idx += 1;
        }
        len -= 1;
        Some(temp)
    }

    pub fn isFull(&mut self) -> bool {
        len == N
    }

    pub fn isEmpty(&mut self) -> bool {
        len == 0
    }
}