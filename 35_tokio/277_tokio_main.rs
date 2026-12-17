// 277: tokio: a real async runtime
//
// Section 19 built a tiny executor to run futures. tokio is the executor
// most Rust programs use: it runs many tasks on a few threads, and comes with
// async versions of timers, sockets and channels. #[tokio::main] turns an
// async main into a normal one that starts the runtime.
//
// Inside async code, never call blocking functions such as
// std::thread::sleep: that stops a whole thread of the runtime. Use the
// async versions, such as tokio::time::sleep, and .await them.
//
// Run: ./run 277

use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn make_tea() -> &'static str {
    sleep(Duration::from_millis(300)).await; // waits without blocking
    "tea"
}

async fn make_toast() -> &'static str {
    sleep(Duration::from_millis(200)).await;
    "toast"
}

#[tokio::main]
async fn main() {
    let start = Instant::now();

    // One after the other: 300 + 200 ms.
    let tea = make_tea().await;
    let toast = make_toast().await;
    println!("{tea} and {toast} after {}ms", start.elapsed().as_millis());

    // join! runs both at the same time, in this one task: about 300 ms.
    let start = Instant::now();
    let (tea, toast) = tokio::join!(make_tea(), make_toast());
    println!("{tea} and {toast} after {}ms", start.elapsed().as_millis());

    // Futures are still lazy (lesson 194): this does nothing until awaited.
    let later = make_tea();
    println!("not started yet");
    println!("{}", later.await);
}

// TRY IT: replace sleep in make_toast with std::thread::sleep, and see what
// happens to the time of the join! version.
