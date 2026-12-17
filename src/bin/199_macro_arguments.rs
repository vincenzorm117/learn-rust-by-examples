// 199: Macro arguments
//
// Each argument has a kind: `expr` is any expression, `ident` a name, `ty` a
// type. An `expr` is inserted as a unit, so precedence is not a problem,
// unlike in C. It is evaluated once for every time it appears in the output.
//
// Run: ./run 199

macro_rules! show {
    ($e:expr) => {
        println!("{} = {:?}", stringify!($e), $e)
    };
}

macro_rules! double {
    ($e:expr) => {
        $e * 2
    };
}

macro_rules! limits {
    ($t:ty) => {
        println!("{}: {} to {}", stringify!($t), <$t>::MIN, <$t>::MAX)
    };
}

fn main() {
    show!(1 + 2);
    show!("abc".len());
    println!("{}", double!(1 + 2)); // 6, not 5
    limits!(i8);
    limits!(u16);
}

// TRY IT: change show! so that it also returns the value, as dbg! does. Hint:
// a block with a let.
