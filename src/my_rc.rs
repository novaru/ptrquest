use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::NonNull;

pub struct RcBox<T> {
    ref_count: usize,
    value: T,
}

pub struct MyRc<T> {
    ptr: NonNull<RcBox<T>>,
    _marker: PhantomData<RcBox<T>>,
}

impl<T> MyRc<T> {
    pub fn new(value: T) -> Self {
        let boxed = Box::new(RcBox {
            ref_count: 1,
            value: value,
        });

        MyRc {
            ptr: NonNull::new(Box::into_raw(boxed)).unwrap(),
            _marker: PhantomData,
        }
    }

    /// Dereference self.ptr to get the RcBox. Return the ref_count
    pub fn strong_count(&self) -> usize {
        unsafe { self.ptr.as_ref().ref_count }
    }
}

impl<T> Clone for MyRc<T> {
    fn clone(&self) -> Self {
        unsafe {
            (*self.ptr.as_ptr()).ref_count += 1;
        }

        MyRc {
            ptr: self.ptr,
            _marker: PhantomData,
        }
    }
}

impl<T> Deref for MyRc<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe { &self.ptr.as_ref().value }
    }
}

impl<T> Drop for MyRc<T> {
    fn drop(&mut self) {
        unsafe {
            (*self.ptr.as_ptr()).ref_count -= 1;
            if self.ptr.as_ref().ref_count == 0 {
                let _ = Box::from_raw(self.ptr.as_ptr());
            }
        }
    }
}
