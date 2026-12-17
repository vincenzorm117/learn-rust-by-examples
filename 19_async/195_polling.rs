// 195: Driving a future by hand
//
// A future has one method, `poll`. It answers `Ready(value)` or `Pending`. The
// waker in the context is how a future says "poll me again"; this lesson uses
// one that does nothing. `pin!` promises that the future will not move in
// memory while it is being run.
//
// Run: ./run 195

use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn compute() -> i32 {
    println!("now running");
    42
}

fn main() {
    let mut future = pin!(compute());
    let mut context = Context::from_waker(Waker::noop());

    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => println!("ready: {value}"),
        Poll::Pending => println!("not finished yet"),
    }
}

// TRY IT: poll std::future::pending::<i32>() instead. It is never ready.
