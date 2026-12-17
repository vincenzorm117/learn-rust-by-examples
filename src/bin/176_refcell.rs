// 176: RefCell: borrow rules checked at run time
//
// `RefCell` hands out real references to its contents through `borrow` and
// `borrow_mut`. The rule of many readers or one writer still holds, but it is
// checked while running, and breaking it panics.
//
// Run: ./run 176

use std::cell::RefCell;

fn main() {
    let list = RefCell::new(vec![1, 2]); // not mut

    list.borrow_mut().push(3);
    println!("{:?}", list.borrow());

    let reader = list.borrow();
    // try_borrow_mut reports a conflict; borrow_mut would panic here.
    println!("{}", list.try_borrow_mut().is_err());
    println!("{}", reader.len());

    drop(reader); // ends the borrow
    println!("{}", list.try_borrow_mut().is_ok());
}

// TRY IT: replace the first try_borrow_mut() call with borrow_mut().len() and
// read the panic.
