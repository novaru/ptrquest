use crate::my_rc::MyRc;

#[test]
fn test_myrc_new() {
    let rc = MyRc::new(42);
    assert_eq!(*rc, 42);
    assert_eq!(rc.strong_count(), 1);
}

#[test]
fn test_myrc_clone() {
    let rc1 = MyRc::new(String::from("hello"));
    assert_eq!(rc1.strong_count(), 1);

    let rc2 = rc1.clone();
    assert_eq!(rc1.strong_count(), 2);
    assert_eq!(rc2.strong_count(), 2);

    assert_eq!(*rc1, "hello");
    assert_eq!(*rc2, "hello");
}

#[test]
fn test_myrc_drop_decrements() {
    let rc1 = MyRc::new(100);
    let rc2 = rc1.clone();
    let rc3 = rc1.clone();

    assert_eq!(rc1.strong_count(), 3);

    drop(rc2);
    assert_eq!(rc1.strong_count(), 2);

    drop(rc3);
    assert_eq!(rc1.strong_count(), 1);
}

#[test]
#[allow(unused)]
fn test_myrc_multiple_clones() {
    let rc1 = MyRc::new(vec![1, 2, 3]);
    let rc2 = rc1.clone();
    let rc3 = rc1.clone();
    let rc4 = rc2.clone();

    assert_eq!(rc1.strong_count(), 4);
    assert_eq!(rc1.len(), 3);
    assert_eq!(rc4[1], 2);
}

#[test]
fn test_myrc_shared_ownership() {
    let rc1 = MyRc::new(String::from("shared"));

    let rc2 = {
        let rc_temp = rc1.clone();
        assert_eq!(rc1.strong_count(), 2);
        rc_temp
    }; // rc_temp goes out of scope but rc2 is returned

    assert_eq!(rc1.strong_count(), 2);
    assert_eq!(*rc2, "shared");
}

#[test]
fn test_myrc_deref_coercion() {
    let rc = MyRc::new(String::from("hello"));

    // String methods should work via Deref
    assert_eq!(rc.len(), 5);
    assert!(rc.starts_with("hel"));
}
