use crate::my_arc::MyArc;
use std::thread;

#[test]
fn test_myarc_new() {
    let arc = MyArc::new(42);
    assert_eq!(*arc, 42);
    assert_eq!(arc.strong_count(), 1);
}

#[test]
fn test_myarc_clone() {
    let arc1 = MyArc::new(String::from("hello"));
    let arc2 = arc1.clone();

    assert_eq!(*arc1, "hello");
    assert_eq!(*arc2, "hello");
    assert_eq!(arc1.strong_count(), 2);
}

#[test]
fn test_myarc_thread_safety() {
    let arc = MyArc::new(vec![1, 2, 3]);
    let arc_clone = arc.clone();

    let handle = thread::spawn(move || {
        // arc_clone moved into thread
        assert_eq!(arc_clone.len(), 3);
        assert_eq!(arc_clone[0], 1);
    });

    // Original arc still valid
    assert_eq!(arc.len(), 3);

    handle.join().unwrap();
}

#[test]
fn test_myarc_multiple_threads() {
    let arc = MyArc::new(100);
    let mut handles = vec![];

    for _ in 0..10 {
        let arc_clone = arc.clone();
        let handle = thread::spawn(move || {
            assert_eq!(*arc_clone, 100);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(arc.strong_count(), 1); // All clones dropped
}

#[test]
fn test_myarc_drop_in_threads() {
    use std::sync::Arc as StdArc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let drop_count = StdArc::new(AtomicUsize::new(0));

    struct DropCounter {
        count: StdArc<AtomicUsize>,
    }

    impl Drop for DropCounter {
        fn drop(&mut self) {
            self.count.fetch_add(1, Ordering::SeqCst);
        }
    }

    let arc = MyArc::new(DropCounter {
        count: drop_count.clone(),
    });

    let mut handles = vec![];
    for _ in 0..5 {
        let arc_clone = arc.clone();
        let handle = thread::spawn(move || {
            let _ = arc_clone;
            // arc_clone dropped at end of scope
        });
        handles.push(handle);
    }

    drop(arc);

    for handle in handles {
        handle.join().unwrap();
    }

    // Should only drop once
    assert_eq!(drop_count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_myarc_stress_test() {
    let arc = MyArc::new(String::from("shared"));
    let mut handles = vec![];

    for i in 0..100 {
        let arc_clone = arc.clone();
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                assert_eq!(*arc_clone, "shared");
            }
            i // Return i to avoid unused warning
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(arc.strong_count(), 1);
}
