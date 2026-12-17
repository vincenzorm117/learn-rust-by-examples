// 197: Writing your own future
//
// Implement `Future` to describe something that takes time. When it is not
// ready, it must arrange for the waker to be called later, or nobody will poll
// it again. Here a helper thread does that. The executor is the one from
// lesson 196.
//
// Run: ./run 197

use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::{Context, Poll, Wake};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

struct Sleep {
    until: Instant,
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, context: &mut Context) -> Poll<()> {
        let now = Instant::now();
        if now >= self.until {
            println!("  poll: ready");
            return Poll::Ready(());
        }
        println!("  poll: pending");
        let waker = context.waker().clone();
        let wait = self.until - now;
        thread::spawn(move || {
            thread::sleep(wait);
            waker.wake();
        });
        Poll::Pending
    }
}

fn sleep(millis: u64) -> Sleep {
    Sleep { until: Instant::now() + Duration::from_millis(millis) }
}

struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Arc::new(ThreadWaker(thread::current())).into();
    let mut context = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}

fn main() {
    block_on(async {
        println!("first nap");
        sleep(20).await;
        println!("second nap");
        sleep(20).await;
        println!("awake");
    });
}

// TRY IT: remove the waker.wake() line. Why does the program hang? (Ctrl-C
// stops it.)
//
// Next: ./quiz 19 (Async)
