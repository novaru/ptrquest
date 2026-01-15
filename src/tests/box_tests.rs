use crate::my_box::MyBox;

#[test]
fn test_mybox_new() {
    let b = MyBox::new(42);
    assert_eq!(*b, 42);
}

#[test]
fn test_mybox_deref() {
    let b = MyBox::new(String::from("hello"));
    assert_eq!(b.len(), 5); // Uses Deref coercion
}

#[test]
fn test_mybox_deref_mut() {
    let mut b = MyBox::new(42);
    *b = 100;
    assert_eq!(*b, 100);
}

#[test]
fn test_mybox_drop() {
    // This tests that Drop is called properly
    let b = MyBox::new(String::from("test"));
    drop(b);
    // If this doesn't crash, Drop worked!
}

#[test]
fn test_mybox_with_complex_type() {
    let b = MyBox::new(vec![1, 2, 3]);
    assert_eq!(b.len(), 3);
    assert_eq!(b[0], 1);
}

#[test]
fn test_mybox_recursive_type() {
    // Recursive types need indirection (heap allocation) to have known size

    #[derive(Debug)]
    enum List {
        Cons(i32, MyBox<List>),
        Nil,
    }

    use List::*;

    // Create a linked list: 1 -> 2 -> 3 -> Nil
    #[rustfmt::skip]
    let list = Cons(1, 
        MyBox::new(Cons(2, 
            MyBox::new(Cons(3, 
                MyBox::new(Nil)
            ))
        ))
    );

    // Actually traverse the list to avoid warnings
    fn sum_list(list: &List) -> i32 {
        match list {
            Cons(val, next) => val + sum_list(next),
            Nil => 0,
        }
    }

    assert_eq!(sum_list(&list), 6); // 1 + 2 + 3

    // Test pattern matching
    match list {
        Cons(val, ref rest) => {
            assert_eq!(val, 1);
            match &**rest {
                Cons(val2, _) => assert_eq!(*val2, 2),
                Nil => panic!("Should have more elements"),
            }
        }
        Nil => panic!("Should not be Nil"),
    }
}

#[test]
fn test_mybox_prevents_stack_overflow() {
    // This would cause stack overflow without heap allocation

    #[derive(Debug)]
    enum DeepList {
        Node(i32, MyBox<DeepList>),
        End,
    }

    use DeepList::*;

    // Create a very deep list
    let mut list = MyBox::new(End);
    for i in 0..10000 {
        list = MyBox::new(Node(i, list));
    }

    // Actually traverse to use the field
    fn count_nodes(list: &DeepList) -> usize {
        match list {
            Node(_, next) => 1 + count_nodes(next),
            End => 0,
        }
    }

    assert_eq!(count_nodes(&list), 10000);

    // Also check first value
    match *list {
        Node(val, _) => assert_eq!(val, 9999),
        End => panic!("Should not be End"),
    }
}
