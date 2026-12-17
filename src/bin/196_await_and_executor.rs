// 196: await, and a small executor
//
// Inside `async` code, `.await` runs another future and waits for its result
// without blocking the thread. `block_on` below is a complete executor for one
// future: poll it, sleep until woken, repeat.
//
// Run: ./run 196

use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake};
use std::thread::{self, Thread};

struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark(); // wake the sleeping thread
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Arc::new(ThreadWaker(thread::current())).into();
    let mut context = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(), // sleep until unpark
        }
    }
}

async fn fetch(id: u32) -> String {
    format!("item {id}")
}

async fn fetch_both() -> String {
    let a = fetch(1).await;
    let b = fetch(2).await;
    format!("{a} and {b}")
}

fn main() {
    println!("{}", block_on(fetch_both()));
    println!("{}", block_on(async { 1 + 1 })); // an async block

    // fetch(3).await; // ERROR E0728: `await` is only allowed inside `async`
}

// TRY IT: make fetch return a Result and use ? together with .await.
