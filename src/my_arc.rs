use std::marker::PhantomData;
use std::ops::{Deref, Drop};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::usize;

pub struct ArcBox<T> {
    ref_count: AtomicUsize,
    data: T,
}

pub struct MyArc<T> {
    ptr: NonNull<ArcBox<T>>,
    _mark: PhantomData<ArcBox<T>>,
}

unsafe impl<T: Send + Sync> Send for MyArc<T> {}
unsafe impl<T: Send + Sync> Sync for MyArc<T> {}

impl<T> MyArc<T> {
    pub fn new(data: T) -> Self {
        let boxed = Box::new(ArcBox {
            ref_count: AtomicUsize::new(1),
            data,
        });

        Self {
            ptr: NonNull::new(Box::into_raw(boxed)).unwrap(),
            _mark: PhantomData,
        }
    }

    /// Count the reference by loading the atomic counter.
    /// `SeqCst` not only order memory the same way as release/acquire ordering
    /// _(everything that happened-before a store in one thread becomes a visible
    /// side effect in the thread that did a load)_, but also establish a single
    /// total modification order of all atomic operations that are so tagged.
    /// Read: [memory_order_seq_cst](https://en.cppreference.com/w/cpp/atomic/memory_order.html#Sequentially-consistent_ordering)
    pub fn strong_count(&self) -> usize {
        unsafe { (*self.ptr.as_ptr()).ref_count.load(Ordering::SeqCst) }
    }
}

impl<T> Clone for MyArc<T> {
    fn clone(&self) -> Self {
        unsafe {
            (*self.ptr.as_ptr())
                .ref_count
                .fetch_add(1, Ordering::SeqCst);
        }

        Self {
            ptr: self.ptr,
            _mark: PhantomData,
        }
    }
}

impl<T> Deref for MyArc<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe { &self.ptr.as_ref().data }
    }
}

impl<T> Drop for MyArc<T> {
    fn drop(&mut self) {
        unsafe {
            if (*self.ptr.as_ptr())
                .ref_count
                .fetch_sub(1, Ordering::SeqCst)
                == 1
            {
                let _ = Box::from_raw(self.ptr.as_ptr());
            }
        }
    }
}
