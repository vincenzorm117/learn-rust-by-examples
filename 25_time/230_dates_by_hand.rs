// 230: From a timestamp to a date
//
// The standard library stops at "seconds since 1970": it has no calendar, no
// time zones and no date formatting. Most programs use a crate such as
// `jiff` or `chrono` for that. Turning a timestamp into a UTC date is a nice
// exercise though, and shows why dates are harder than they look.
//
// The trick, by Howard Hinnant, is to count years from March, so that the
// leap day falls at the very end of each year.
//
// Run: ./run 230

use std::time::{SystemTime, UNIX_EPOCH};

// Days since 1970-01-01 to (year, month, day).
fn date_from_days(days: i64) -> (i64, u32, u32) {
    let days = days + 719_468; // count from 0000-03-01 instead
    let era = days.div_euclid(146_097); // 400-year blocks
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153; // 0 = March
    let day = (day_of_year - (153 * month_from_march + 2) / 5 + 1) as u32;
    let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn weekday(days: i64) -> &'static str {
    // 1970-01-01 was a Thursday.
    ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"][days.rem_euclid(7) as usize]
}

fn format_utc(timestamp: i64) -> String {
    let days = timestamp.div_euclid(86_400);
    let seconds = timestamp.rem_euclid(86_400);
    let (year, month, day) = date_from_days(days);
    format!(
        "{} {year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        weekday(days),
        seconds / 3600,
        seconds % 3600 / 60,
        seconds % 60
    )
}

fn main() {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
    println!("now:  {}", format_utc(now));
    println!("zero: {}", format_utc(0));
    println!("leap: {}", format_utc(951_782_400)); // a leap day in 2000
    println!("2038: {}", format_utc(i32::MAX as i64)); // where 32-bit time ends
    println!("past: {}", format_utc(-14_182_940)); // before 1970

    // Local time needs the time zone rules of the operating system. Section
    // 30 asks macOS for them with localtime_r.
}

// TRY IT: write the reverse, days_from_date(year, month, day), and check
// that it undoes date_from_days for every day from 1900 to 2100.
