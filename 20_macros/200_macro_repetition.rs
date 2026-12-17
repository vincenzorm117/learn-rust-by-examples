// 200: Repetition in macros
//
// `$( ... ),*` matches any number of items separated by commas. The same
// notation in the output repeats the code once for each item. This is how
// `vec!` accepts any number of values, which functions cannot do.
//
// Run: ./run 200

macro_rules! my_vec {
    ( $( $item:expr ),* $(,)? ) => { // $(,)? allows a trailing comma
        {
            let mut v = Vec::new();
            $( v.push($item); )*
            v
        }
    };
}

macro_rules! map {
    ( $( $key:expr => $value:expr ),* $(,)? ) => {
        std::collections::BTreeMap::from([ $( ($key, $value) ),* ])
    };
}

fn main() {
    println!("{:?}", my_vec![1, 2, 3]);

    let ages = map! {
        "Ada" => 36,
        "Alan" => 41,
    };
    println!("{ages:?}");
}

// TRY IT: write sum!(1, 2, 3) that expands to 0 + 1 + 2 + 3.
