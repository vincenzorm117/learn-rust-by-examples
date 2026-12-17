// Worked answers for quiz 19: Async
//
// There is often more than one good answer. If the tests pass, yours is fine.

use std::cell::RefCell;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

// 1. `lookup` answers with the price of one item. Await it for each item in
// the basket and add up the prices. Pass on the first error with ?. (Lesson
// 196)
async fn lookup(item: &str) -> Result<u32, String> {
    match item {
        "tea" => Ok(3),
        "cake" => Ok(5),
        _ => Err(format!("no price for {item}")),
    }
}

async fn basket_price(items: &[&str]) -> Result<u32, String> {
    let mut total = 0;
    for item in items {
        total += lookup(item).await?;
    }
    Ok(total)
}

// 2. Poll the future until it is ready. Answer with its value and with how
// often you had to poll it. (Lesson 195)
fn count_polls<F: Future>(future: F) -> (F::Output, u32) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return (value, polls);
        }
    }
}

// 3. Write a future that is Pending the first time it is polled and Ready from
// then on. Before answering Pending, it must call the waker, so that it is
// polled again. This lets other tasks run in between. (Lesson 197)
#[derive(Default)]
struct YieldNow {
    yielded: bool,
}

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<()> {
        if self.yielded {
            return Poll::Ready(());
        }
        self.yielded = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

// 4. Write a future that runs two others at the same time. Whenever it is
// polled, it polls each one that has not finished yet. Once both have
// finished, it is ready with both results. (Option::take gets a result out of
// its field.) (Lesson 197)
type BoxFuture<T> = Pin<Box<dyn Future<Output = T>>>;

struct Join<T> {
    a: BoxFuture<T>,
    b: BoxFuture<T>,
    a_result: Option<T>,
    b_result: Option<T>,
}

impl<T> Join<T> {
    fn new(a: impl Future<Output = T> + 'static, b: impl Future<Output = T> + 'static) -> Self {
        Join { a: Box::pin(a), b: Box::pin(b), a_result: None, b_result: None }
    }
}

impl<T: Unpin> Future for Join<T> {
    type Output = (T, T);

    fn poll(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<(T, T)> {
        let this = &mut *self; // an ordinary &mut Join, easier to work with
        if this.a_result.is_none()
            && let Poll::Ready(value) = this.a.as_mut().poll(context)
        {
            this.a_result = Some(value);
        }
        if this.b_result.is_none()
            && let Poll::Ready(value) = this.b.as_mut().poll(context)
        {
            this.b_result = Some(value);
        }
        if this.a_result.is_none() || this.b_result.is_none() {
            return Poll::Pending;
        }
        match (this.a_result.take(), this.b_result.take()) {
            (Some(a), Some(b)) => Poll::Ready((a, b)),
            _ => Poll::Pending,
        }
    }
}

// 5. Write a proper executor for one future. When the future is Pending, the
// thread must sleep with thread::park until the waker wakes it. ThreadWaker
// needs its `wake` method, too. (Lesson 196)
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

// 6. Write an executor for many tasks. Take the first task from the queue and
// poll it. If it is Pending, put it at the back; if it is Ready, it is
// finished. Continue until no task is left. Waker::noop() will do here.
// (Lesson 196)
use std::collections::VecDeque;

#[derive(Default)]
struct Tasks {
    queue: VecDeque<Pin<Box<dyn Future<Output = ()>>>>,
}

impl Tasks {
    fn spawn(&mut self, future: impl Future<Output = ()> + 'static) {
        self.queue.push_back(Box::pin(future));
    }

    fn run_all(&mut self) {
        let mut context = Context::from_waker(Waker::noop());
        while let Some(mut task) = self.queue.pop_front() {
            if task.as_mut().poll(&mut context).is_pending() {
                self.queue.push_back(task);
            }
        }
    }
}
