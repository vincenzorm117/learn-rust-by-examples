// 168: Working on groups of neighbours
//
// Slices can be walked in overlapping windows or in separate chunks.
// `partition` sorts the items into two groups by a test.
//
// Run: ./run 168

fn main() {
    let temps = [12, 15, 11, 18, 20];

    let changes: Vec<i32> = temps.windows(2).map(|w| w[1] - w[0]).collect();
    println!("{changes:?}");

    for chunk in temps.chunks(2) {
        println!("{chunk:?}"); // the last one may be shorter
    }

    let (cold, warm): (Vec<i32>, Vec<i32>) = temps.into_iter().partition(|&t| t < 15);
    println!("{cold:?} {warm:?}");
}

// TRY IT: use windows and all to check whether a slice is sorted.
