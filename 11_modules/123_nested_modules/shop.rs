// Loaded by `mod shop;` in main.rs.

mod price; // loads shop/price.rs

pub use price::with_tax; // callers can write shop::with_tax

const CURRENCY: &str = "EUR"; // private, but visible to child modules

pub fn receipt(cents: u32) -> String {
    format!("Total: {}", price::format_price(with_tax(cents)))
}
