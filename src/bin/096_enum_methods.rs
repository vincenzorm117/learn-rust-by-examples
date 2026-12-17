// 096: Methods on enums, and matches!
//
// An `impl` block works for enums just as for structs. `matches!` tests a
// value against a pattern and gives a `bool`.
//
// Run: ./run 96

enum Task {
    Todo,
    Doing { percent: u8 },
    Done,
}

impl Task {
    fn is_finished(&self) -> bool {
        matches!(self, Task::Done | Task::Doing { percent: 100 })
    }

    fn advance(self) -> Task {
        match self {
            Task::Todo => Task::Doing { percent: 50 },
            Task::Doing { .. } | Task::Done => Task::Done,
        }
    }
}

fn main() {
    let mut task = Task::Todo;
    println!("{}", task.is_finished());
    task = task.advance();
    println!("{}", task.is_finished());
    task = task.advance();
    println!("{}", task.is_finished());
}

// TRY IT: add a method that describes the task in words, including the
// percentage.
//
// Next: ./quiz 8 (Enums and pattern matching)
