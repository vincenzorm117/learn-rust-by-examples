// Worked answers for quiz 25: Time
//
// There is often more than one good answer. If the tests pass, yours is fine.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// 1. Write a Duration in hours, minutes and seconds, leaving out leading
// parts that are zero, and ignoring fractions of a second: 3723 seconds is
// "1h 2m 3s", 125 seconds "2m 5s", 7200 seconds "2h 0m 0s", and anything
// under a second "0s". (Lesson 226)
fn format_duration(duration: Duration) -> String {
    let total = duration.as_secs();
    let (hours, minutes, seconds) = (total / 3600, total % 3600 / 60, total % 60);
    if hours > 0 {
        format!("{hours}h {minutes}m {seconds}s")
    } else if minutes > 0 {
        format!("{minutes}m {seconds}s")
    } else {
        format!("{seconds}s")
    }
}

// 2. Read a duration such as "1h30m", "45s", "2m5s" or "250ms": one or more
// numbers, each followed by a unit (h, m, s or ms). Answer None for anything
// else, including an empty string. (Lesson 226)
fn parse_duration(text: &str) -> Option<Duration> {
    if text.is_empty() {
        return None;
    }
    let mut total = Duration::ZERO;
    let mut rest = text;
    while !rest.is_empty() {
        let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        if digits == 0 {
            return None;
        }
        let number: u64 = rest[..digits].parse().ok()?;
        rest = &rest[digits..];
        // "ms" must be tried before "m".
        let (unit, length) = if rest.starts_with("ms") {
            (Duration::from_millis(1), 2)
        } else if rest.starts_with('h') {
            (Duration::from_secs(3600), 1)
        } else if rest.starts_with('m') {
            (Duration::from_secs(60), 1)
        } else if rest.starts_with('s') {
            (Duration::from_secs(1), 1)
        } else {
            return None;
        };
        total += unit * u32::try_from(number).ok()?;
        rest = &rest[length..];
    }
    Some(total)
}

// 3. Run `f` the given number of times, and answer with the average time
// that one run took. Zero runs take Duration::ZERO. (Lesson 227)
fn average_time(runs: u32, mut f: impl FnMut()) -> Duration {
    if runs == 0 {
        return Duration::ZERO;
    }
    let start = Instant::now();
    for _ in 0..runs {
        f();
    }
    start.elapsed() / runs
}

// 4. A stopwatch that can be paused. `elapsed` counts only the time while it
// was running. (Lesson 227)
struct Stopwatch {
    before: Duration,                // the time from earlier runs
    running_since: Option<Instant>, // None while paused
}

impl Stopwatch {
    // A new stopwatch is running.
    fn start() -> Stopwatch {
        Stopwatch { before: Duration::ZERO, running_since: Some(Instant::now()) }
    }

    fn pause(&mut self) {
        if let Some(since) = self.running_since.take() {
            self.before += since.elapsed();
        }
    }

    fn resume(&mut self) {
        if self.running_since.is_none() {
            self.running_since = Some(Instant::now());
        }
    }

    fn elapsed(&self) -> Duration {
        self.before + self.running_since.map_or(Duration::ZERO, |since| since.elapsed())
    }
}

// 5. Seconds from 1970-01-01 to the given time, negative for earlier times.
// (Lesson 228)
fn unix_seconds(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_secs() as i64,
        // Round towards minus infinity, as for times after 1970.
        Err(error) => {
            let before = error.duration();
            let seconds = before.as_secs() as i64;
            if before.subsec_nanos() > 0 { -seconds - 1 } else { -seconds }
        }
    }
}

// 6. Call `check` every `interval` until it answers true, and answer true.
// If that has not happened by the time `limit` is up, answer false. Call it
// at least once, even with a zero limit. (Lesson 229)
fn wait_until(limit: Duration, interval: Duration, mut check: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        if check() {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        std::thread::sleep(interval.min(deadline - now));
    }
}

// 7. The number of days from 1970-01-01 to a date: the reverse of
// date_from_days in lesson 230. Years divisible by 4 are leap years, except
// those divisible by 100 but not by 400. Any way that works is fine; a loop
// over years and months is easier than lesson 230's formula. (Lesson 230)
fn days_from_date(year: i64, month: u32, day: u32) -> i64 {
    fn is_leap(year: i64) -> bool {
        year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
    }
    fn year_length(year: i64) -> i64 {
        if is_leap(year) { 366 } else { 365 }
    }

    let mut days = 0;
    if year >= 1970 {
        days += (1970..year).map(year_length).sum::<i64>();
    } else {
        days -= (year..1970).map(year_length).sum::<i64>();
    }
    let month_lengths = [31, if is_leap(year) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    days += month_lengths[..month as usize - 1].iter().sum::<i64>();
    days + i64::from(day) - 1
}

// 8. Write a timestamp in the ISO 8601 format used by many file formats and
// web APIs: "2000-02-29T12:30:05Z" (Z means UTC). Copy what you need from
// lesson 230. (Lesson 230)
fn iso_8601(timestamp: i64) -> String {
    // date_from_days, from lesson 230.
    fn date_from_days(days: i64) -> (i64, u32, u32) {
        let days = days + 719_468;
        let era = days.div_euclid(146_097);
        let day_of_era = days.rem_euclid(146_097);
        let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let day = (day_of_year - (153 * month_from_march + 2) / 5 + 1) as u32;
        let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 } as u32;
        (year_of_era + era * 400 + i64::from(month <= 2), month, day)
    }

    let (year, month, day) = date_from_days(timestamp.div_euclid(86_400));
    let seconds = timestamp.rem_euclid(86_400);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds / 3600,
        seconds % 3600 / 60,
        seconds % 60
    )
}
