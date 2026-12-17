//! Areas of simple shapes. A library crate: it has no main, and other
//! packages use it as a dependency.
//!
//! Comments that start with //! describe the crate itself, and /// comments
//! describe the item below them. `cargo doc` turns both into a web page, and
//! `cargo test` runs the examples in them (lesson 224).

/// The area of a rectangle.
///
/// ```
/// assert_eq!(shapes::rectangle(3, 4), 12);
/// ```
pub fn rectangle(width: u32, height: u32) -> u32 {
    width * height
}

/// The area of a square: a rectangle with equal sides.
///
/// Lines that start with `# ` run, but are hidden in the documentation:
///
/// ```
/// # let side = 5;
/// assert_eq!(shapes::square(side), 25);
/// ```
pub fn square(side: u32) -> u32 {
    rectangle(side, side)
}

/// The area of a triangle, rounded down.
///
/// ```should_panic
/// // The height must not be zero, so this example panics, as intended.
/// shapes::triangle(3, 0);
/// ```
pub fn triangle(base: u32, height: u32) -> u32 {
    assert!(height > 0, "a triangle needs a height");
    base * height / 2
}

/// Describes an area in words. Only there with the `describe` feature.
#[cfg(feature = "describe")]
pub fn describe(area: u32) -> String {
    match area {
        0..=9 => format!("a small area of {area}"),
        _ => format!("a large area of {area}"),
    }
}
