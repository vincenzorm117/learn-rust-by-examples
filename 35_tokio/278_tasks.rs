// 278: Tasks: tokio::spawn
//
// tokio::spawn starts a future as a separate task, like thread::spawn starts
// a thread, and returns a JoinHandle to await its result. Tasks are cheap:
// a few hundred bytes each, so thousands are fine where thousands of threads
// would not be. The runtime moves them between its threads, so what they
// capture must be Send and 'static (lesson 193), which is why `move` is
// common.
//
// JoinSet collects many tasks and hands back results as they finish.
// spawn_blocking runs blocking or CPU-heavy code on a separate pool of
// threads, so it does not hold up the async tasks.
//
// Run: ./run 278

use std::time::{Duration, Instant};
use tokio::task::JoinSet;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        sleep(Duration::from_millis(50)).await;
        6 * 7
    });
    // The task runs on its own; awaiting the handle gets its result, or an
    // error if it panicked.
    println!("{:?}", handle.await);

    // Ten thousand tasks, each sleeping 100ms, take about 100ms in all.
    let start = Instant::now();
    let mut set = JoinSet::new();
    for i in 0..10_000_u64 {
        set.spawn(async move {
            sleep(Duration::from_millis(100)).await;
            i
        });
    }
    let mut total = 0;
    while let Some(result) = set.join_next().await {
        total += result.unwrap();
    }
    println!("sum {total} from 10000 tasks in {}ms", start.elapsed().as_millis());

    // Heavy computing belongs on the blocking pool.
    let primes = tokio::task::spawn_blocking(|| (2..50_000_u32).filter(|&n| (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0)).count())
        .await
        .unwrap();
    println!("{primes} primes");

    // A panicking task does not bring the program down. (Its message still
    // appears, on stderr.)
    let failing = tokio::spawn(async { panic!("task failed") });
    println!("panicked: {}", failing.await.unwrap_err().is_panic());

    // Aborting a task that would run for a long time.
    let endless = tokio::spawn(sleep(Duration::from_secs(1000)));
    endless.abort();
    println!("cancelled: {}", endless.await.unwrap_err().is_cancelled());
}

// TRY IT: make the tasks sleep for random-ish times (i % 7 * 10 ms) and print
// the order in which join_next hands them back.
