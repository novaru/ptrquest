use std::ops::{Deref, DerefMut};
use std::{cell::UnsafeCell, panic};

#[derive(Debug, Clone, Copy)]
enum BorrowState {
    Unused,        // Not borrowed at all
    Shared(usize), // Number of shared borrows
    Exclusive,     // No need to track count, only one exclusive borrow allowed
}

pub struct MyRefCell<T> {
    value: UnsafeCell<T>,
    borrow_state: UnsafeCell<BorrowState>,
}

pub struct Ref<'a, T> {
    value: &'a T,
    borrow_state: &'a UnsafeCell<BorrowState>,
}

pub struct RefMut<'a, T> {
    value: &'a mut T,
    borrow_state: &'a UnsafeCell<BorrowState>,
}

impl<T> MyRefCell<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: UnsafeCell::new(value),
            borrow_state: UnsafeCell::new(BorrowState::Unused),
        }
    }

    pub fn borrow(&self) -> Ref<'_, T> {
        unsafe {
            let state = &mut *self.borrow_state.get();

            use BorrowState::*;
            match state {
                Unused => *state = Shared(1),
                Shared(n) => *state = Shared(*n + 1),
                Exclusive => panic!("already mutably borrowed"),
            }

            Ref {
                value: &*self.value.get(),
                borrow_state: &self.borrow_state,
            }
        }
    }

    pub fn borrow_mut(&self) -> RefMut<'_, T> {
        unsafe {
            let state = &mut *self.borrow_state.get();

            use BorrowState::*;
            match state {
                Unused => *state = Exclusive,
                Shared(_) => panic!("already borrowed"),
                Exclusive => panic!("already mutably borrowed"),
            }

            RefMut {
                value: &mut *self.value.get(),
                borrow_state: &self.borrow_state,
            }
        }
    }
}

impl<'a, T> Deref for Ref<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<'a, T> Drop for Ref<'a, T> {
    fn drop(&mut self) {
        unsafe {
            let state = &mut *self.borrow_state.get();

            use BorrowState::*;
            match state {
                Shared(1) => *state = Unused,
                Shared(n) => *state = Shared(*n - 1),
                _ => unreachable!(),
            }
        }
    }
}

impl<'a, T> Deref for RefMut<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<'a, T> DerefMut for RefMut<'a, T> {
    // No type Target here!
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value
    }
}

impl<'a, T> Drop for RefMut<'a, T> {
    fn drop(&mut self) {
        unsafe { *self.borrow_state.get() = BorrowState::Unused }
    }
}
