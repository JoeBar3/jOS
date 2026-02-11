pub struct SimpleMutex<T> {
    locked: core::sync::atomic::AtomicBool,
    data: core::cell::UnsafeCell<T>,
}

impl <T> SimpleMutex<T> {
    pub fn new() -> Self {
        Self {
            locked: core::sync::atomic::AtomicBool::new(false),
            data: core::cell::UnsafeCell::new(data),
        }
    }

    pub fn lock(&self) -> SimpleMutexGuard<T> {
        while self.locked.compare_exchange(false, true, core::sync::atomic::Ordering::Acquire, core::sync::atomic::Ordering::Relaxed).is_err() {
            core::hint::spin_loop();
        }
        SimpleMutexGuard{ 
            locked: &self.locked,
            data: unsafe {&mut *self.data.get()} 
        }
    }
}

pub struct SimpleMutexGuard<'a, T> {
    locked: &'a AtomicBool,
    data: &'a mut T,
}

impl<'a, T> Drop for SimpleMutexGuard<'a, T> {
    fn drop(&mut self) {
        self.locked.store(false, core::sync::atomic::Ordering::Release);
    }
}

impl<'a, T> Deref for SimpleMutexGuard<'a,T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.data
    }
}

impl<'a, T> DerefMut for SimplexMutexGuard<'a,T> {
    fn deref_mut(&mut self) -> &mut T {
        self.data
    }
}