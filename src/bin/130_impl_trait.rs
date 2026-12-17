// 130: impl Trait in signatures
//
// As a parameter type, `impl Trait` is a short way to write a generic with a
// bound. As a return type, it means "some type with this trait", without
// naming which one. All return paths must give the same type.
//
// Run: ./run 130

use std::fmt::Display;

fn show(item: impl Display) {
    println!("<{item}>");
}

fn label(n: i32) -> impl Display {
    format!("item #{n}") // callers only know that it can be displayed
}

// fn mixed(b: bool) -> impl Display { if b { 1 } else { "one" } } // ERROR E0308: types differ

fn main() {
    show(5);
    show("text");
    show(label(7));
}

// TRY IT: try calling .len() on the result of label(7) and explain the error.
