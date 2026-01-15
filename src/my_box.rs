use std::ops::{Deref, DerefMut};

#[derive(Debug)]
pub struct MyBox<T> {
    // TODO: Add a field that holds a raw mutable pointer to T
    // Hint: *mut T
    ptr: *mut T,
}

impl<T> MyBox<T> {
    pub fn new(value: T) -> Self {
        MyBox {
            ptr: Box::into_raw(Box::new(value)),
        }
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { &*self.ptr }
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.ptr }
    }
}
