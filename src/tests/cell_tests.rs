use crate::my_cell::MyRefCell;

#[test]
fn test_mycell_new() {
    let cell = MyRefCell::new(42);
    assert_eq!(*cell.borrow(), 42);
}

#[test]
fn test_mycell_multiple_immutable_borrows() {
    let cell = MyRefCell::new(String::from("hello"));

    let r1 = cell.borrow();
    let r2 = cell.borrow();
    let r3 = cell.borrow();

    assert_eq!(*r1, "hello");
    assert_eq!(*r2, "hello");
    assert_eq!(*r3, "hello");
}

#[test]
fn test_mycell_mutable_borrow() {
    let cell = MyRefCell::new(42);

    {
        let mut r = cell.borrow_mut();
        *r = 100;
    }

    assert_eq!(*cell.borrow(), 100);
}

#[test]
#[should_panic(expected = "already mutably borrowed")]
fn test_mycell_panic_immutable_after_mutable() {
    let cell = MyRefCell::new(42);

    let _r_mut = cell.borrow_mut();
    let _r = cell.borrow(); // Should panic!
}

#[test]
#[should_panic(expected = "already borrowed")]
fn test_mycell_panic_mutable_after_immutable() {
    let cell = MyRefCell::new(42);

    let _r = cell.borrow();
    let _r_mut = cell.borrow_mut(); // Should panic!
}

#[test]
#[should_panic(expected = "already mutably borrowed")]
fn test_mycell_panic_mutable_after_mutable() {
    let cell = MyRefCell::new(42);

    let _r1 = cell.borrow_mut();
    let _r2 = cell.borrow_mut(); // Should panic!
}

#[test]
fn test_mycell_borrow_after_drop() {
    let cell = MyRefCell::new(vec![1, 2, 3]);

    {
        let r = cell.borrow();
        assert_eq!(r.len(), 3);
    } // r is dropped here

    // Should be able to borrow mutably now
    let mut r_mut = cell.borrow_mut();
    r_mut.push(4);
    assert_eq!(r_mut.len(), 4);
}

#[test]
fn test_mycell_deref_coercion() {
    let cell = MyRefCell::new(String::from("hello"));

    let r = cell.borrow();
    assert_eq!(r.len(), 5);
    assert!(r.starts_with("hel"));
}

#[test]
fn test_mycell_modify_through_refmut() {
    let cell = MyRefCell::new(vec![1, 2, 3]);

    {
        let mut r = cell.borrow_mut();
        r.push(4);
        r.push(5);
    }

    assert_eq!(*cell.borrow(), vec![1, 2, 3, 4, 5]);
}
