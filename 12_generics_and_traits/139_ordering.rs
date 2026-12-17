// 139: Making types comparable
//
// `PartialOrd` enables `<`, and `Ord` enables sorting. Derived versions
// compare fields from top to bottom, so field order matters. Write `cmp` by
// hand for any other order.
//
// Run: ./run 139

use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
}

#[derive(Debug, PartialEq, Eq)]
struct Task {
    name: &'static str, // lesson 148
    priority: u32,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        // highest priority first, then by name
        other.priority.cmp(&self.priority).then(self.name.cmp(other.name))
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    println!("{}", Version { major: 1, minor: 9 } < Version { major: 2, minor: 0 });
    println!("{:?}", 3.cmp(&5));

    let mut tasks = vec![
        Task { name: "b", priority: 1 },
        Task { name: "c", priority: 5 },
        Task { name: "a", priority: 1 },
    ];
    tasks.sort();
    for task in &tasks {
        println!("{} {}", task.priority, task.name);
    }
}

// TRY IT: swap the two fields of Version. What does the first comparison print
// now?
