// Worked answers for quiz 20: Macros
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Write a macro without arguments that becomes the number 42. (Lesson 198)
macro_rules! answer {
    () => {
        42
    };
}

// 2. Write a macro that squares an expression. square!(1 + 2) must give 9, and
// the expression must be evaluated only once. (Lesson 199)
macro_rules! square {
    ($e:expr) => {{
        let value = $e;
        value * value
    }};
}

// 3. Write a macro that gives the expression and its value as text:
// describe!(2 * 3) becomes "2 * 3 = 6". Use {:?} for the value. (Lesson 199)
macro_rules! describe {
    ($e:expr) => {
        format!("{} = {:?}", stringify!($e), $e)
    };
}

// 4. Write a macro that defines a function with the given name, which answers
// with the given i32. Only the body is missing. (Lesson 198)
macro_rules! constant_fn {
    ($name:ident, $value:expr) => {
        fn $name() -> i32 {
            $value
        }
    };
}

constant_fn!(seven, 7);
constant_fn!(dozen, 6 * 2);

// 5. Write a macro that adds up any number of expressions. sum!() gives 0.
// (Lesson 200)
macro_rules! sum {
    ($( $e:expr ),*) => {
        0 $( + $e )*
    };
}

// 6. Write a macro like vec!, which turns every item into a String with
// to_string. Allow a comma after the last item. (Lesson 200)
macro_rules! strings {
    ($( $e:expr ),* $(,)?) => {
        vec![ $( $e.to_string() ),* ]
    };
}

// 7. Write a macro with three patterns: convert!(5 km to m) gives 5000,
// convert!(3 h to min) gives 180, and convert!(2 m to cm) gives 200. Hint: an
// expr cannot be followed by a word, but a `literal` can. (Lesson 201)
macro_rules! convert {
    ($n:literal km to m) => {
        $n * 1000
    };
    ($n:literal h to min) => {
        $n * 60
    };
    ($n:literal m to cm) => {
        $n * 100
    };
}

// 8. Write a recursive macro that gives the smallest of one or more
// expressions. Evaluate each expression only once. (Lesson 202)
macro_rules! smallest {
    ($only:expr) => {
        $only
    };
    ($first:expr, $( $rest:expr ),+) => {{
        let a = $first;
        let b = smallest!($( $rest ),+);
        if a < b { a } else { b }
    }};
}

// 9. Write a macro for maps: hash_map! { "a" => 1, "b" => 2 }. A comma after
// the last pair is allowed, and an empty map as well. (Lesson 200)
use std::collections::HashMap;

macro_rules! hash_map {
    ($( $key:expr => $value:expr ),* $(,)?) => {{
        let mut map = HashMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}

// 10. Write a macro that defines a simple enum together with a method `name`,
// which gives the variant's name as text. Only the method's body is missing.
// Hint: repeat a match arm for each variant. (Lesson 201)
macro_rules! named_enum {
    ($name:ident { $( $variant:ident ),* $(,)? }) => {
        #[derive(Clone, Copy)]
        enum $name {
            $( $variant ),*
        }

        impl $name {
            fn name(self) -> &'static str {
                match self {
                    $( $name::$variant => stringify!($variant), )*
                }
            }
        }
    };
}

named_enum!(Fruit { Apple, Pear, Plum });
