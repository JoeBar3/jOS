use core::cell::UnsafeCell;

use crate::utils::circular_queue::CircularQueue;

pub struct UartBuffer<const N: usize> {
    inner: core::cell::UnsafeCell<super::circular_queue::CircularQueue<u8, 256>>,
}

unsafe impl <const N: usize> Sync for UartBuffer<N> {}

impl<const N: usize> UartBuffer<N> {
    pub fn new() -> Self {
        Self {
            inner: UnsafeCell::new(CircularQueue::new(0))
        }
    }

    pub fn get(&self) -> &mut CircularQueue<u8, N> {
        unsafe {&mut *self.inner.get()}
    }
}