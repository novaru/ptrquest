use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::{
    LockResult, Mutex as StdMutex, MutexGuard as StdMutexGuard, PoisonError, TryLockError,
    TryLockResult,
};

pub struct MutexGuard<'a, T> {
    _guard: StdMutexGuard<'a, ()>, // Reference to the lock (to unlock on drop)
    data: &'a mut T,               // Mutable reference to the data
}

impl<T> Deref for MutexGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.data
    }
}

impl<T> DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.data
    }
}

impl<T> Drop for MutexGuard<'_, T> {
    fn drop(&mut self) {}
}

/// SAFETY: MutexGuard can be `sent` between threads if T can
unsafe impl<T: Send> Send for MutexGuard<'_, T> {}

/// SAFETY: MutexGuard can be `shared` (but only one exists) if T is Sync
unsafe impl<T: Sync> Sync for MutexGuard<'_, T> {}

pub struct MyMutex<T> {
    inner: StdMutex<()>, // The actual lock (use `()` as a marker)
    data: UnsafeCell<T>, // The protected data
}

impl<T> MyMutex<T> {
    pub fn new(value: T) -> Self {
        Self {
            inner: StdMutex::new(()),
            data: UnsafeCell::new(value),
        }
    }

    pub fn get_mut(&mut self) -> LockResult<&mut T> {
        let _ = self.inner.get_mut();
        Ok(unsafe { &mut *self.data.get() })
    }

    pub fn into_inner(self) -> LockResult<T>
    where
        T: Sized,
    {
        let _ = self.inner.into_inner();
        Ok(self.data.into_inner())
    }

    pub fn lock(&self) -> LockResult<MutexGuard<'_, T>> {
        match self.inner.lock() {
            Ok(guard) => {
                let data = unsafe { &mut *self.data.get() };
                Ok(MutexGuard {
                    _guard: guard,
                    data,
                })
            }
            Err(poisoned) => {
                // Lock is poisoned (another thread panicked while holding it)
                // For simplicity, return the guard but wrapped in Err
                let data = unsafe { &mut *self.data.get() };
                Err(PoisonError::new(MutexGuard {
                    _guard: poisoned.into_inner(),
                    data,
                }))
            }
        }
    }

    pub fn try_lock(&self) -> TryLockResult<MutexGuard<'_, T>> {
        match self.inner.try_lock() {
            Ok(guard) => {
                let data = unsafe { &mut *self.data.get() };
                Ok(MutexGuard {
                    _guard: guard,
                    data,
                })
            }
            Err(_) => Err(TryLockError::WouldBlock),
        }
    }
}

/// SAFETY: MyMutex can be `sent` between threads if T can
unsafe impl<T: Send> Send for MyMutex<T> {}

/// SAFETY: MyMutex can be `shared` between threads (via &MyMutex) if T can be sent
unsafe impl<T: Send> Sync for MyMutex<T> {}
