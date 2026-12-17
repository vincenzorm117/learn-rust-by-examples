// 228: SystemTime: the time of day
//
// SystemTime is the computer's clock: the one that shows the date. It is
// usually measured from the "Unix epoch", 1970-01-01 00:00:00 UTC, so a
// timestamp is a number of seconds since then.
//
// Unlike Instant, this clock can be changed by the user or by the network
// time service, so it can even go backwards. That is why duration_since
// answers with a Result.
//
// Run: ./run 228

use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() {
    let now = SystemTime::now();
    let since_epoch = now.duration_since(UNIX_EPOCH).expect("the clock is before 1970");
    println!("Unix timestamp: {}", since_epoch.as_secs());
    println!("in milliseconds: {}", since_epoch.as_millis());

    // Going from a timestamp back to a SystemTime. Durations are never
    // negative, so times before 1970 are subtracted.
    let moon_landing = UNIX_EPOCH - Duration::from_secs(14_182_940);
    println!("{:?} days since the moon landing", now.duration_since(moon_landing).map(|d| d.as_secs() / 86_400));

    // The other way round fails, because the result would be negative. The
    // error still holds the duration.
    match moon_landing.duration_since(now) {
        Ok(duration) => println!("in the future by {duration:?}"),
        Err(error) => println!("in the past by {} days", error.duration().as_secs() / 86_400),
    }

    // Files carry SystemTimes: when they were last changed, for example.
    let modified = std::fs::metadata(file!()).and_then(|meta| meta.modified()).unwrap();
    let age = now.duration_since(modified).unwrap_or(Duration::ZERO);
    println!("{} was changed {} minutes ago", file!(), age.as_secs() / 60);

    // elapsed() is the same as SystemTime::now().duration_since(...).
    println!("{:?}", modified.elapsed().is_ok());
}

// TRY IT: print how many full days old you are, given your birthday as a
// timestamp. (lesson 230 turns timestamps into dates)
