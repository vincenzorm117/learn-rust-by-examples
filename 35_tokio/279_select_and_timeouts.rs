// 279: select!, timeouts and intervals
//
// tokio::select! waits for several futures at once and runs the branch of
// whichever finishes first. The others are dropped, which cancels them: a
// future that is dropped simply never continues. timeout is a select! with a
// sleep, and interval ticks at a steady rate.
//
// Cancelling by dropping is powerful, but a future can be stopped at any
// .await, so keep work between awaits consistent.
//
// Run: ./run 279

use std::time::{Duration, Instant};
use tokio::time::{interval, sleep, timeout};

async fn slow_answer(ms: u64, answer: &'static str) -> &'static str {
    sleep(Duration::from_millis(ms)).await;
    answer
}

#[tokio::main]
async fn main() {
    tokio::select! {
        a = slow_answer(100, "from the first") => println!("winner: {a}"),
        b = slow_answer(50, "from the second") => println!("winner: {b}"),
    }

    // A time limit on any future.
    println!("{:?}", timeout(Duration::from_millis(80), slow_answer(50, "in time")).await);
    println!("{:?}", timeout(Duration::from_millis(80), slow_answer(500, "too late")).await);

    // Ticking every 100ms, until a deadline.
    let start = Instant::now();
    let mut ticker = interval(Duration::from_millis(100));
    let deadline = sleep(Duration::from_millis(450));
    tokio::pin!(deadline); // select! in a loop needs to poll the same sleep each time
    loop {
        tokio::select! {
            _ = ticker.tick() => println!("tick at {}ms", start.elapsed().as_millis()),
            _ = &mut deadline => {
                println!("done at {}ms", start.elapsed().as_millis());
                break;
            }
        }
    }
}

// TRY IT: add a third branch to the first select! that answers after 50ms
// too. Which one wins? Look up `biased;` in select!'s documentation.
