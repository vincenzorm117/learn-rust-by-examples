// Quiz 25: Time (lessons 226-230)
//
// Replace each todo!() with your own code, then run: ./quiz 25
// Check just one challenge, such as number 3: ./quiz 25 3
// Worked answers: quiz_answers.rs, next to this file
//
// Some tests measure real time, so they take a moment, and could fail on a
// very busy computer. Run them again if one fails by a few milliseconds.

#![allow(unused)]

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// 1. Write a Duration in hours, minutes and seconds, leaving out leading
// parts that are zero, and ignoring fractions of a second: 3723 seconds is
// "1h 2m 3s", 125 seconds "2m 5s", 7200 seconds "2h 0m 0s", and anything
// under a second "0s". (Lesson 226)
fn format_duration(duration: Duration) -> String {
    todo!()
}

// 2. Read a duration such as "1h30m", "45s", "2m5s" or "250ms": one or more
// numbers, each followed by a unit (h, m, s or ms). Answer None for anything
// else, including an empty string. (Lesson 226)
fn parse_duration(text: &str) -> Option<Duration> {
    todo!()
}

// 3. Run `f` the given number of times, and answer with the average time
// that one run took. Zero runs take Duration::ZERO. (Lesson 227)
fn average_time(runs: u32, mut f: impl FnMut()) -> Duration {
    todo!()
}

// 4. A stopwatch that can be paused. `elapsed` counts only the time while it
// was running. (Lesson 227)
struct Stopwatch {
    // add your own fields
}

impl Stopwatch {
    // A new stopwatch is running.
    fn start() -> Stopwatch {
        todo!()
    }

    fn pause(&mut self) {
        todo!()
    }

    fn resume(&mut self) {
        todo!()
    }

    fn elapsed(&self) -> Duration {
        todo!()
    }
}

// 5. Seconds from 1970-01-01 to the given time, negative for earlier times.
// (Lesson 228)
fn unix_seconds(time: SystemTime) -> i64 {
    todo!()
}

// 6. Call `check` every `interval` until it answers true, and answer true.
// If that has not happened by the time `limit` is up, answer false. Call it
// at least once, even with a zero limit. (Lesson 229)
fn wait_until(limit: Duration, interval: Duration, mut check: impl FnMut() -> bool) -> bool {
    todo!()
}

// 7. The number of days from 1970-01-01 to a date: the reverse of
// date_from_days in lesson 230. Years divisible by 4 are leap years, except
// those divisible by 100 but not by 400. Any way that works is fine; a loop
// over years and months is easier than lesson 230's formula. (Lesson 230)
fn days_from_date(year: i64, month: u32, day: u32) -> i64 {
    todo!()
}

// 8. Write a timestamp in the ISO 8601 format used by many file formats and
// web APIs: "2000-02-29T12:30:05Z" (Z means UTC). Copy what you need from
// lesson 230. (Lesson 230)
fn iso_8601(timestamp: i64) -> String {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_format_duration() {
    assert_eq!(format_duration(Duration::from_secs(3723)), "1h 2m 3s");
    assert_eq!(format_duration(Duration::from_secs(125)), "2m 5s");
    assert_eq!(format_duration(Duration::from_secs(7200)), "2h 0m 0s");
    assert_eq!(format_duration(Duration::from_millis(59_999)), "59s");
    assert_eq!(format_duration(Duration::from_millis(400)), "0s");
    assert_eq!(format_duration(Duration::from_secs(100 * 3600)), "100h 0m 0s");
}

#[test]
fn c02_parse_duration() {
    assert_eq!(parse_duration("1h30m"), Some(Duration::from_secs(5400)));
    assert_eq!(parse_duration("45s"), Some(Duration::from_secs(45)));
    assert_eq!(parse_duration("2m5s"), Some(Duration::from_secs(125)));
    assert_eq!(parse_duration("250ms"), Some(Duration::from_millis(250)));
    assert_eq!(parse_duration("1s500ms"), Some(Duration::from_millis(1500)));
    assert_eq!(parse_duration(""), None);
    assert_eq!(parse_duration("10"), None);
    assert_eq!(parse_duration("h"), None);
    assert_eq!(parse_duration("5 m"), None);
    assert_eq!(parse_duration("3d"), None);
}

#[test]
fn c03_average_time() {
    let mut calls = 0;
    let average = average_time(4, || {
        calls += 1;
        std::thread::sleep(Duration::from_millis(10));
    });
    assert_eq!(calls, 4);
    assert!(average >= Duration::from_millis(10) && average < Duration::from_millis(40), "{average:?}");
    assert_eq!(average_time(0, || panic!("must not run")), Duration::ZERO);
}

#[test]
fn c04_stopwatch() {
    let mut watch = Stopwatch::start();
    std::thread::sleep(Duration::from_millis(30));
    watch.pause();
    let paused_at = watch.elapsed();
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(watch.elapsed(), paused_at, "time passed while paused");
    watch.pause(); // pausing twice changes nothing
    watch.resume();
    std::thread::sleep(Duration::from_millis(30));
    watch.resume(); // resuming twice changes nothing
    let total = watch.elapsed();
    assert!(total >= Duration::from_millis(60) && total < Duration::from_millis(75), "{total:?}");
}

#[test]
fn c05_unix_seconds() {
    assert_eq!(unix_seconds(UNIX_EPOCH), 0);
    assert_eq!(unix_seconds(UNIX_EPOCH + Duration::from_millis(1_500)), 1);
    assert_eq!(unix_seconds(UNIX_EPOCH - Duration::from_secs(86_400)), -86_400);
    assert!(unix_seconds(SystemTime::now()) > 1_700_000_000);
}

#[test]
fn c06_wait_until() {
    let start = Instant::now();
    let mut calls = 0;
    assert!(wait_until(Duration::from_secs(1), Duration::from_millis(10), || {
        calls += 1;
        calls == 3
    }));
    assert_eq!(calls, 3);
    assert!(start.elapsed() >= Duration::from_millis(20), "it did not wait between calls");

    let start = Instant::now();
    assert!(!wait_until(Duration::from_millis(50), Duration::from_millis(10), || false));
    let took = start.elapsed();
    assert!(took >= Duration::from_millis(50) && took < Duration::from_millis(120), "{took:?}");

    let mut called = false;
    assert!(!wait_until(Duration::ZERO, Duration::from_millis(10), || {
        called = true;
        false
    }));
    assert!(called);
}

#[test]
fn c07_days_from_date() {
    assert_eq!(days_from_date(1970, 1, 1), 0);
    assert_eq!(days_from_date(1970, 1, 2), 1);
    assert_eq!(days_from_date(1969, 12, 31), -1);
    assert_eq!(days_from_date(2000, 3, 1), 11_017);
    assert_eq!(days_from_date(2000, 2, 29), 11_016);
    assert_eq!(days_from_date(1900, 3, 1), -25_508);
    assert_eq!(days_from_date(2026, 12, 17), 20_804);
}

#[test]
fn c08_iso_8601() {
    assert_eq!(iso_8601(0), "1970-01-01T00:00:00Z");
    assert_eq!(iso_8601(951_827_405), "2000-02-29T12:30:05Z");
    assert_eq!(iso_8601(-1), "1969-12-31T23:59:59Z");
    assert_eq!(iso_8601(1_797_534_794), "2026-12-17T19:13:14Z");
}
