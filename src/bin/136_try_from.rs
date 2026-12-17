// 136: TryFrom: conversions that can fail
//
// When some values cannot be converted, use `try_from`, which returns a
// `Result`. Between number types it is the safe alternative to `as`.
//
// Run: ./run 136

#[derive(Debug)]
struct Even(u32);

impl TryFrom<u32> for Even {
    type Error = String;

    fn try_from(n: u32) -> Result<Self, Self::Error> {
        if n % 2 == 0 { Ok(Even(n)) } else { Err(format!("{n} is odd")) }
    }
}

fn main() {
    println!("{:?}", u8::try_from(200_i32));
    println!("{:?}", u8::try_from(300_i32));
    println!("{}", 300_i32 as u8); // silently wrong

    println!("{:?}", Even::try_from(8));
    println!("{:?}", Even::try_from(7));
    if let Ok(Even(n)) = Even::try_from(10) {
        println!("{n}");
    }
}

// TRY IT: implement std::str::FromStr for Even so that "8".parse::<Even>()
// works.
