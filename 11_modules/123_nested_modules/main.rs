// 123: Nested modules, super and re-exports
//
// `shop.rs` contains `mod price;`, so that module lives in `shop/price.rs`.
// `super::` refers to the parent module and `crate::` to the top of the
// program. `pub use` offers an inner item under a shorter path.
//
// Run: ./run 123

mod shop; // loads shop.rs, which loads shop/price.rs

fn main() {
    println!("{}", shop::receipt(1000));

    // Thanks to `pub use` in shop.rs, the inner path is not needed.
    println!("{}", shop::with_tax(200));
}

// TRY IT: add a function to price.rs marked pub(super) and find out who can
// call it.
//
// Next: ./quiz 11 (Modules)
