// 284: regex: taking text apart with captures
//
// Parentheses in a pattern form groups, and `captures` answers what each
// group matched. Groups can have names, (?<name>...), which reads better
// than numbers. captures_iter goes through every match in a text, which
// makes parsing logs and similar line formats short work.
//
// Run: ./run 284

use regex::Regex;
use std::collections::BTreeMap;

fn main() {
    let version = Regex::new(r"^v?(\d+)\.(\d+)\.(\d+)$").unwrap();
    if let Some(parts) = version.captures("v1.84.0") {
        // 0 is the whole match, then the groups in order.
        println!("major {} minor {} patch {}", &parts[1], &parts[2], &parts[3]);
    }
    println!("{:?}", version.captures("1.2").is_none());

    let log = "\
2026-12-01 10:00:01 INFO  user=ada action=login
2026-12-01 10:00:07 WARN  user=bo action=password-failed
2026-12-01 10:01:12 INFO  user=ada action=upload size=2048
2026-12-01 10:02:40 ERROR user=cy action=upload size=999999
2026-12-01 10:03:00 WARN  user=bo action=password-failed";

    let line = Regex::new(r"(?m)^(?<date>\S+) (?<time>\S+) (?<level>\w+)\s+user=(?<user>\w+) action=(?<action>[\w-]+)").unwrap();
    let mut per_level: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in line.captures_iter(log) {
        *per_level.entry(entry.name("level").unwrap().as_str()).or_default() += 1;
        if &entry["level"] != "INFO" {
            println!("{} {} by {}", &entry["time"], &entry["action"], &entry["user"]);
        }
    }
    println!("{per_level:?}");

    // Optional parts: the size is only there on some lines.
    let size = Regex::new(r"size=(\d+)").unwrap();
    let total: u64 = size.captures_iter(log).map(|c| c[1].parse::<u64>().unwrap()).sum();
    println!("uploaded {total} bytes");

    // Captures in replacements: reorder a date.
    let date = Regex::new(r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})").unwrap();
    println!("{}", date.replace("due 2026-12-24", "$d/$m/$y"));
}

// TRY IT: parse "key=value" pairs anywhere in a line into a HashMap, with
// captures_iter and the pattern (\w+)=(\S+).
