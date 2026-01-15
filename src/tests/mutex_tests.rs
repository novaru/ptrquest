use crate::my_mutex::MyMutex;
use std::sync::Arc;
use std::thread;

#[test]
fn test_mutex_new() {
    let mutex = MyMutex::new(42);
    let guard = mutex.lock().unwrap();
    assert_eq!(*guard, 42);
}

#[test]
fn test_mutex_lock_unlock() {
    let mutex = MyMutex::new(0);

    {
        let mut guard = mutex.lock().unwrap();
        *guard = 10;
    } // Lock released here

    let guard = mutex.lock().unwrap();
    assert_eq!(*guard, 10);
}

#[test]
fn test_mutex_multiple_threads() {
    let counter = Arc::new(MyMutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                let mut num = counter.lock().unwrap();
                *num += 1;
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(*counter.lock().unwrap(), 1000);
}

#[test]
fn test_mutex_try_lock() {
    let mutex = MyMutex::new(42);

    let guard = mutex.lock().unwrap();

    // try_lock should fail while lock is held
    assert!(mutex.try_lock().is_err());

    drop(guard);

    // Now try_lock should succeed
    let guard2 = mutex.try_lock().unwrap();
    assert_eq!(*guard2, 42);
}

#[test]
fn test_mutex_deref_mut() {
    let mutex = MyMutex::new(vec![1, 2, 3]);

    {
        let mut guard = mutex.lock().unwrap();
        guard.push(4);
        guard.push(5);
    }

    let guard = mutex.lock().unwrap();
    assert_eq!(*guard, vec![1, 2, 3, 4, 5]);
}

#[test]
fn test_mutex_get_mut() {
    let mut mutex = MyMutex::new(42);

    // get_mut doesn't need to lock (we have &mut)
    let data = mutex.get_mut().unwrap();
    *data = 100;

    assert_eq!(*mutex.lock().unwrap(), 100);
}

#[test]
fn test_mutex_into_inner() {
    let mutex = MyMutex::new(String::from("hello"));
    let data = mutex.into_inner().unwrap();
    assert_eq!(data, "hello");
}

#[test]
fn test_mutex_contention() {
    let mutex = Arc::new(MyMutex::new(0));
    let mut handles = vec![];

    // High contention: many threads competing for lock
    for i in 0..50 {
        let mutex = Arc::clone(&mutex);
        let handle = thread::spawn(move || {
            let mut total = 0;
            for _ in 0..20 {
                let mut num = mutex.lock().unwrap();
                *num += 1;
                total += *num;
            }
            total + i // Use i to avoid warning
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(*mutex.lock().unwrap(), 1000);
}

#[test]
fn test_mutex_arc_usage() {
    // Common pattern: Arc<Mutex<T>>
    let data = Arc::new(MyMutex::new(vec![1, 2, 3]));

    let data_clone = data.clone();
    let handle = thread::spawn(move || {
        data_clone.lock().unwrap().push(4);
    });

    handle.join().unwrap();

    assert_eq!(*data.lock().unwrap(), vec![1, 2, 3, 4]);
}

// Little bit more advanced test case
#[test]
#[should_panic]
fn test_mutex_poison() {
    let mutex = Arc::new(MyMutex::new(0));
    let mutex2 = mutex.clone();

    let _ = thread::spawn(move || {
        let _guard = mutex2.lock().unwrap();
        panic!("Poisoning the mutex!");
    })
    .join();

    // Mutex should be poisoned
    mutex.lock().unwrap(); // This should panic or return Err
}

#[test]
fn test_mutex_poison_recovery() {
    let mutex = Arc::new(MyMutex::new(vec![1, 2, 3]));
    let mutex2 = mutex.clone();

    let _ = thread::spawn(move || {
        let mut guard = mutex2.lock().unwrap();
        guard.push(4);
        panic!("Oops!");
    })
    .join();

    // Even if poisoned, we can still access the data
    match mutex.lock() {
        Ok(guard) => {
            // If not poisoned
            assert_eq!(*guard, vec![1, 2, 3, 4]);
        }
        Err(poisoned) => {
            // If poisoned, we can still get the data
            let guard = poisoned.into_inner();
            assert_eq!(*guard, vec![1, 2, 3, 4]);
        }
    }
}
