# Smart Pointers in Rust - Learning Repository

A hands-on guide to understanding and implementing smart pointers in Rust from scratch.

## Table of Contents

1. [Overview](#overview)
2. [Project Structure](#project-structure)
3. [Core Concepts](#core-concepts)
4. [Implementation Guide](#implementation-guide)
5. [Send vs Sync](#send-vs-sync)
6. [Common Patterns](#common-patterns)
7. [FAQ](#faq)

---

## Overview

This repository demonstrates how to build smart pointers in Rust, covering:

- **MyBox**: Basic heap-allocated pointer
- **MyRc**: Reference-counted pointer (single-threaded)
- **MyCell**: Interior mutability with runtime borrow checking
- **MyArc**: Atomic reference counting (thread-safe)
- **MyMutex**: Thread-safe mutual exclusion

Each implementation teaches fundamental Rust concepts: unsafe code, trait implementations, memory management, and concurrency primitives.

---

## Project Structure

```
smart_pointers/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs
│   ├── my_box.rs
│   ├── my_rc.rs
│   ├── my_cell.rs
│   ├── my_arc.rs
│   ├── my_mutex.rs
│   └── tests/
│       ├── mod.rs
│       ├── box_tests.rs
│       ├── rc_tests.rs
│       ├── cell_tests.rs
│       ├── arc_tests.rs
│       └── mutex_tests.rs
```

---

## Core Concepts

### 1. Raw Pointers

Raw pointers bypass Rust's safety guarantees:

```rust
let x = 42;
let ptr: *const i32 = &x;

unsafe {
    println!("{}", *ptr);  // Dereferencing requires unsafe
}
```

**Why unsafe?** Raw pointers might be null, dangling, unaligned, or pointing to invalid data.

### 2. Box and Heap Allocation

`Box::new()` allocates on the heap:

```rust
let boxed = Box::new(42);           // Allocate on heap
let ptr = Box::into_raw(boxed);     // Get raw pointer, give up ownership
// Now YOU are responsible for freeing memory

unsafe {
    let _ = Box::from_raw(ptr);     // Take ownership back, will free on drop
}
```

**Why this pattern?**
- `Box::new()`: Easy heap allocation with proper alignment and size calculation
- `Box::into_raw()`: Extract raw pointer for custom smart pointer implementation
- `Box::from_raw()`: Convert back to Box for proper cleanup (runs destructors, frees memory)

### 3. NonNull

`NonNull<T>` is a raw pointer that's guaranteed non-null:

```rust
use std::ptr::NonNull;

let ptr: NonNull<i32> = NonNull::new(raw_ptr).unwrap();

// as_ptr() - returns *mut T
// as_ref() - returns &T (in unsafe block)
```

### 4. PhantomData

`PhantomData<T>` is a zero-sized type that tells the compiler about ownership:

```rust
use std::marker::PhantomData;

struct MyBox<T> {
    ptr: *mut T,
    _marker: PhantomData<T>,  // "We logically own a T"
}
```

**Why PhantomData?**

1. **Ownership marker**: Tells compiler we "own" T even though it's behind a raw pointer
2. **Drop check**: Ensures T outlives our smart pointer
3. **Zero cost**: Takes no space in memory

**Without PhantomData:**
```rust
struct BadBox<T> {
    ptr: *mut T,
    // No PhantomData - compiler doesn't know we own T
}

fn dangerous() {
    let x = String::from("hello");
    let bx = BadBox { ptr: &mut x as *mut _ };
    drop(x);  // Compiler might allow this
    // bx still has pointer to freed memory
}
```

**With PhantomData:**
```rust
struct GoodBox<T> {
    ptr: *mut T,
    _marker: PhantomData<T>,
}

fn safe() {
    let x = String::from("hello");
    let bx = GoodBox { ptr: &mut x as *mut _, _marker: PhantomData };
    drop(x);  // Compile error: x is borrowed by bx
}
```

### 5. UnsafeCell

`UnsafeCell<T>` is the only way to get interior mutability:

```rust
use std::cell::UnsafeCell;

struct MyCell<T> {
    value: UnsafeCell<T>,
}

impl<T> MyCell<T> {
    fn set(&self, value: T) {
        unsafe {
            *self.value.get() = value;  // Mutate through &self
        }
    }
}
```

**Why needed?** Rust assumes `&self` means immutable. `UnsafeCell` tells the compiler "this might mutate even through shared references."

### 6. Deref and DerefMut Traits

These traits enable the `*` operator:

```rust
use std::ops::{Deref, DerefMut};

impl<T> Deref for MyBox<T> {
    type Target = T;
    
    fn deref(&self) -> &T {
        unsafe { &*self.ptr }
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.ptr }
    }
}
```

**Note:** `DerefMut` requires `Deref` first. You cannot implement only `DerefMut`.

---

## Implementation Guide

### MyBox: Single Ownership, Heap Allocated

```rust
pub struct MyBox<T> {
    ptr: *mut T,
    _marker: PhantomData<T>,
}

impl<T> MyBox<T> {
    pub fn new(value: T) -> Self {
        let boxed = Box::new(value);
        MyBox {
            ptr: Box::into_raw(boxed),
            _marker: PhantomData,
        }
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        unsafe {
            let _ = Box::from_raw(self.ptr);
        }
    }
}
```

**Key points:**
- Single ownership (not Clone)
- Implements DerefMut (can mutate)
- Drop converts back to Box for proper cleanup

### MyRc: Reference Counting (Single-threaded)

```rust
struct RcBox<T> {
    ref_count: usize,
    value: T,
}

pub struct MyRc<T> {
    ptr: NonNull<RcBox<T>>,
    _marker: PhantomData<RcBox<T>>,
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

impl<T> Drop for MyRc<T> {
    fn drop(&mut self) {
        unsafe {
            (*self.ptr.as_ptr()).ref_count -= 1;
            if (*self.ptr.as_ptr()).ref_count == 0 {
                let _ = Box::from_raw(self.ptr.as_ptr());
            }
        }
    }
}
```

**Key points:**
- Shared ownership via reference counting
- Only Deref, no DerefMut (multiple owners cannot mutate)
- Not thread-safe (uses regular usize)

**Why check `ref_count == 0` in Drop?**

Only the last reference should free memory:
```
rc1, rc2, rc3 exist → ref_count = 3
drop(rc1) → ref_count = 2 (don't free, others exist)
drop(rc2) → ref_count = 1 (don't free, rc3 exists)
drop(rc3) → ref_count = 0 (free, no more references)
```

### MyCell: Interior Mutability (Runtime Borrow Checking)

```rust
enum BorrowState {
    Unused,
    Shared(usize),   // Count of immutable borrows
    Exclusive,       // One mutable borrow
}

pub struct MyRefCell<T> {
    value: UnsafeCell<T>,
    borrow_state: UnsafeCell<BorrowState>,
}

pub struct Ref<'a, T> {
    value: &'a T,
    borrow_state: &'a UnsafeCell<BorrowState>,
}

impl<T> MyRefCell<T> {
    pub fn borrow(&self) -> Ref<'_, T> {
        unsafe {
            let state = &mut *self.borrow_state.get();
            match state {
                BorrowState::Unused => *state = BorrowState::Shared(1),
                BorrowState::Shared(n) => *state = BorrowState::Shared(*n + 1),
                BorrowState::Exclusive => panic!("already mutably borrowed"),
            }
            Ref {
                value: &*self.value.get(),
                borrow_state: &self.borrow_state,
            }
        }
    }
}

impl<'a, T> Drop for Ref<'a, T> {
    fn drop(&mut self) {
        unsafe {
            let state = &mut *self.borrow_state.get();
            match state {
                BorrowState::Shared(1) => *state = BorrowState::Unused,
                BorrowState::Shared(n) => *state = BorrowState::Shared(*n - 1),
                _ => unreachable!(),
            }
        }
    }
}
```

**Key points:**
- Moves borrow checking from compile-time to runtime
- Allows mutation through `&self` via UnsafeCell
- Guards track borrows and release on drop
- Not thread-safe (no synchronization)

**Why track borrow state at runtime?**

Because all borrows go through `&self`, the compiler cannot distinguish between mutable and immutable borrows. We must check at runtime to enforce Rust's borrowing rules.

**Why count Shared but not Exclusive?**

You can have multiple immutable borrows (need to count how many), but only one mutable borrow at a time (no counting needed).

### MyArc: Atomic Reference Counting (Thread-safe)

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

struct ArcBox<T> {
    ref_count: AtomicUsize,  // Atomic, not usize
    data: T,
}

pub struct MyArc<T> {
    ptr: NonNull<ArcBox<T>>,
    _marker: PhantomData<ArcBox<T>>,
}

unsafe impl<T: Sync + Send> Send for MyArc<T> {}
unsafe impl<T: Sync + Send> Sync for MyArc<T> {}

impl<T> Clone for MyArc<T> {
    fn clone(&self) -> Self {
        unsafe {
            self.ptr.as_ref().ref_count.fetch_add(1, Ordering::SeqCst);
        }
        MyArc {
            ptr: self.ptr,
            _marker: PhantomData,
        }
    }
}

impl<T> Drop for MyArc<T> {
    fn drop(&mut self) {
        unsafe {
            if self.ptr.as_ref().ref_count.fetch_sub(1, Ordering::SeqCst) == 1 {
                let _ = Box::from_raw(self.ptr.as_ptr());
            }
        }
    }
}
```

**Key points:**
- Thread-safe via atomic operations
- `fetch_add`/`fetch_sub` are atomic (no race conditions)
- Only Deref, no DerefMut (shared ownership)
- Implements Send and Sync

**Why `fetch_sub` returns OLD value:**

```rust
// Initial: ref_count = 2

Thread 1: old = fetch_sub(1, ...) → old = 2, count now = 1
Thread 2: old = fetch_sub(1, ...) → old = 1, count now = 0

if old == 1 {
    // Only Thread 2 sees old == 1
    // Only Thread 2 frees memory
}
```

Only ONE thread can see `old == 1`, preventing double-free. The old value tells you "what the count WAS when I decremented," making it clear who's responsible for cleanup.

**Why check `old == 1` not `old == 0`?**

Because we start at 1 (initial single owner). When you see `old == 1`, you're seeing "back to initial state, time to cleanup." It's a perfect symmetry: start at 1, end when you see 1.

**AtomicUsize vs usize:**

| Feature | `usize` | `AtomicUsize` |
|---------|---------|---------------|
| Operations | `+= 1` (read-modify-write, 3 steps) | `fetch_add(1, ...)` (single atomic instruction) |
| Thread-safe | No (race conditions) | Yes (CPU-level atomicity) |
| Cost | Cheap | Slightly more expensive |

**Memory Ordering:**

`Ordering::SeqCst` (Sequential Consistency) ensures all threads see operations in the same order. Prevents CPU from reordering operations that could cause use-after-free.

### MyMutex: Thread-safe Mutual Exclusion

```rust
use std::sync::Mutex as StdMutex;

pub struct MyMutex<T> {
    inner: StdMutex<()>,
    data: UnsafeCell<T>,
}

pub struct MutexGuard<'a, T> {
    _guard: std::sync::MutexGuard<'a, ()>,
    data: &'a mut T,
}

unsafe impl<T: Send> Send for MyMutex<T> {}
unsafe impl<T: Send> Sync for MyMutex<T> {}

impl<T> MyMutex<T> {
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
                let guard = poisoned.into_inner();
                let data = unsafe { &mut *self.data.get() };
                Err(PoisonError::new(MutexGuard {
                    _guard: guard,
                    data,
                }))
            }
        }
    }
}

impl<T> Deref for MutexGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T { self.data }
}

impl<T> DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T { self.data }
}
```

**Key points:**
- Guard pattern: lock is held while guard exists
- Guard implements DerefMut (exclusive access)
- Lock automatically released when guard drops
- Separate lock from data for cleaner design

**Why can MutexGuard have DerefMut but Arc can't?**

`MutexGuard` provides EXCLUSIVE access (only one guard exists at a time). `Arc` allows MULTIPLE owners simultaneously. With multiple owners, mutation would cause data races.

**Why does `get_mut()` not need to lock?**

```rust
pub fn get_mut(&mut self) -> &mut T {
    // We have &mut self, meaning exclusive access already
    // No other references can exist, so no lock needed
    unsafe { &mut *self.data.get() }
}
```

---

## Send vs Sync

### Definitions

**`Send`:** "This type can be **transferred** (moved) between threads"
- Means: Ownership can move from Thread A to Thread B
- Example: `thread::spawn(move || { use_value(t); })`

**`Sync`:** "This type can be **shared** (via `&T`) across threads"
- Means: Multiple threads can have `&T` at the same time
- Equivalently: `T: Sync` means `&T: Send`

### Visual Comparison

**Send (Transfer Ownership):**
```
Thread A owns data
      ↓
   move to Thread B
      ↓
Thread B now owns data (Thread A lost access)
```

**Sync (Share References):**
```
Thread A has &data
      ↓
   Thread B also gets &data
      ↓
Both threads can read simultaneously
```

### Examples

#### Send Example
```rust
let vec = vec![1, 2, 3];  // Vec is Send

thread::spawn(move || {
    println!("{:?}", vec);  // vec moved into thread
});

// vec is no longer accessible here
```

#### Sync Example
```rust
let num = 42;  // i32 is Sync

thread::scope(|s| {
    s.spawn(|| println!("{}", num));  // Borrows num
    s.spawn(|| println!("{}", num));  // Also borrows num
    // Both threads can read simultaneously
});
```

### Common Types

| Type | `Send`? | `Sync`? | Why? |
|------|---------|---------|------|
| `i32` | Yes | Yes | Immutable, copyable |
| `String` | Yes | Yes | Owned, no shared state |
| `Vec<T>` | Yes (if T: Send) | Yes (if T: Sync) | Owned container |
| `&T` | Yes (if T: Sync) | Yes (if T: Sync) | Reference follows T |
| `&mut T` | Yes (if T: Send) | Yes (if T: Sync) | Exclusive access |
| `Rc<T>` | No | No | Non-atomic ref count |
| `Arc<T>` | Yes (if T: Send+Sync) | Yes (if T: Send+Sync) | Atomic ref count |
| `Cell<T>` | Yes (if T: Send) | No | Interior mutability, not thread-safe |
| `RefCell<T>` | Yes (if T: Send) | No | Runtime borrow check, not thread-safe |
| `Mutex<T>` | Yes (if T: Send) | Yes (if T: Send) | Thread-safe interior mutability |
| `MutexGuard<T>` | Yes (if T: Send) | No | Lock should not be shared |

### Why Mutex<T> Requires T: Send for Sync

```rust
unsafe impl<T: Send> Sync for MyMutex<T> {}
//                    ^^^^ Why Send, not Sync?
```

When you share `&Mutex<T>` across threads:
1. Multiple threads call `.lock()`
2. Each gets exclusive access (via `MutexGuard`)
3. The guard gives you `&mut T`
4. Having `&mut T` means you're effectively moving T to that thread temporarily

Therefore, `T` must be `Send` (can move between threads), not necessarily `Sync`.

---

## Common Patterns

### Pattern 1: Shared Immutable Data
```rust
let config = Arc::new(Config::load());
let worker1 = spawn_worker(config.clone());
let worker2 = spawn_worker(config.clone());
// All workers can read config
```

### Pattern 2: Shared Mutable Data
```rust
let counter = Arc::new(Mutex::new(0));
let worker1 = spawn_worker(counter.clone());
let worker2 = spawn_worker(counter.clone());
// Workers can safely mutate counter
```

### Pattern 3: Single-threaded Shared Ownership
```rust
let data = Rc::new(RefCell::new(vec![1, 2, 3]));
let clone = data.clone();
clone.borrow_mut().push(4);
```

### Pattern 4: Recursive Types
```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}

let list = Cons(1, Box::new(Cons(2, Box::new(Nil))));
```

---

## FAQ

### Q1: Why use `unsafe` blocks?

**A:** Raw pointers bypass Rust's safety guarantees. `unsafe` tells the compiler "I'm taking responsibility for correctness." It's required for:
- Dereferencing raw pointers
- Calling unsafe functions
- Accessing mutable statics
- Implementing unsafe traits

### Q2: Why does MyArc not implement DerefMut?

**A:** `Arc` allows multiple owners. With multiple owners, mutation would cause data races:

```rust
// If Arc had DerefMut:
let arc1 = Arc::new(vec![1, 2, 3]);
let arc2 = arc1.clone();

// Thread 1: *arc1 = vec![9, 9, 9];  // Writing
// Thread 2: println!("{:?}", *arc2); // Reading
// Data race!
```

For mutation with Arc, use interior mutability: `Arc<Mutex<T>>` or `Arc<RwLock<T>>`.

### Q3: What would happen if we forgot to implement Drop?

**A:** Memory leak. The heap allocation would never be freed:

```rust
// Without Drop:
{
    let b = MyBox::new(String::from("hello"));
} // b goes out of scope, but memory is leaked
```

### Q4: Can RefCell be used with multiple threads?

**A:** No. `RefCell` is not thread-safe. Use `Mutex` or `RwLock` instead:

```rust
// Single-threaded:
let data = Rc::new(RefCell::new(vec![1, 2, 3]));

// Multi-threaded:
let data = Arc::new(Mutex::new(vec![1, 2, 3]));
```

### Q5: Why does Ref need to implement Drop?

**A:** To decrement the borrow count. Without Drop, the borrow state would never reset:

```rust
// Without Drop for Ref:
{
    let r = cell.borrow();  // Shared(1)
} // r dropped, but state stays Shared(1)

cell.borrow_mut();  // Panics: "already borrowed"
                    // Even though nothing is actually borrowed
```

### Q6: What is mutex poisoning?

**A:** When a thread panics while holding a lock, the mutex becomes "poisoned" to indicate the protected data might be in an inconsistent state:

```rust
let mutex = Arc::new(Mutex::new(vec![1, 2, 3]));
let mutex2 = mutex.clone();

thread::spawn(move || {
    let mut data = mutex2.lock().unwrap();
    data.push(4);
    panic!("Oops!");  // Mutex becomes poisoned
}).join();

// Can still access, but returns Err
match mutex.lock() {
    Ok(data) => { /* mutex not poisoned */ }
    Err(poisoned) => {
        let data = poisoned.into_inner();  // Can recover data
    }
}
```

### Q7: Why separate the lock from data in Mutex?

**A:** Cleaner separation of concerns:

```rust
pub struct MyMutex<T> {
    inner: Mutex<()>,      // Just the lock mechanism
    data: UnsafeCell<T>,   // Just the data
}
```

The lock controls access, `UnsafeCell` provides the data. When you acquire the lock, you get access to the data. This design makes it clear that the lock is independent of the data type.

### Q8: What's the difference between `as_ptr()` and `as_ref()`?

**A:**

```rust
impl<T> NonNull<T> {
    pub fn as_ptr(self) -> *mut T { }      // Returns raw pointer
    pub unsafe fn as_ref(&self) -> &T { }  // Returns reference
}
```

- `as_ptr()`: Returns `*mut T`, can mutate even from `&self`
- `as_ref()`: Returns `&T`, follows normal borrowing rules

```rust
unsafe {
    // Can mutate through raw pointer:
    (*self.ptr.as_ptr()).ref_count += 1;  // Works
    
    // Cannot mutate through reference:
    self.ptr.as_ref().ref_count += 1;  // Error: cannot mutate through &
}
```

### Q9: Why do atomic operations need Ordering?

**A:** `Ordering` controls how the CPU can reorder operations:

- `Relaxed`: No ordering guarantees (fastest, but can reorder)
- `Acquire`: Prevents later operations from moving before this
- `Release`: Prevents earlier operations from moving after this
- `SeqCst`: Strongest guarantee, all threads see same order (safest, slowest)

Without proper ordering, you might get use-after-free:
```rust
// With Relaxed, CPU might reorder:
Thread 1: access data
Thread 1: fetch_sub (might happen before access due to reordering)
Thread 2: fetch_sub → 0, frees memory
Thread 1: accesses freed memory
```

### Q10: Can you create race conditions with MyArc?

**A:** No. `MyArc` prevents data races through:

1. **Atomic reference counting**: `fetch_add`/`fetch_sub` are atomic
2. **Immutable access only**: Only `Deref`, no `DerefMut`
3. **Single cleanup**: Only one thread sees `old == 1` and frees

To mutate data in `Arc`, you must add explicit synchronization: `Arc<Mutex<T>>`.

---

## Running Tests

```bash
# Run all tests
cargo test

# Run specific module
cargo test test_mybox
cargo test test_myrc
cargo test test_mycell
cargo test test_myarc
cargo test test_mutex

# Run with output
cargo test -- --nocapture
```

---

## Further Reading

- [The Rustonomicon](https://doc.rust-lang.org/nomicon/) - Unsafe Rust guide
- [std::ptr](https://doc.rust-lang.org/std/ptr/) - Raw pointer documentation
- [std::sync::atomic](https://doc.rust-lang.org/std/sync/atomic/) - Atomic types
- [Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html) - Thread safety traits

---

## License

MIT
