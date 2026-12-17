// Loaded by `mod price;` in shop.rs.

pub fn with_tax(cents: u32) -> u32 {
    cents + cents / 5
}

pub fn format_price(cents: u32) -> String {
    // super:: is the parent module, here `shop`.
    format!("{}.{:02} {}", cents / 100, cents % 100, super::CURRENCY)
}
