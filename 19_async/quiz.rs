// Quiz 19: Async (lessons 194-197)
//
// Replace each todo!() with your own code, then run: ./quiz 19
// Check just one challenge, such as number 3: ./quiz 19 3
// Worked answers: quiz_answers.rs, next to this file
//
// These challenges are few but larger. `run` below is a very simple executor
// that polls without pause until the future is ready. It is enough for most of
// them, and challenge 5 asks you to write a better one.

#![allow(unused)]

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
    todo!()
}

// 2. Poll the future until it is ready. Answer with its value and with how
// often you had to poll it. (Lesson 195)
fn count_polls<F: Future>(future: F) -> (F::Output, u32) {
    todo!()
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
        todo!()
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
        todo!()
    }
}

// 5. Write a proper executor for one future. When the future is Pending, the
// thread must sleep with thread::park until the waker wakes it. ThreadWaker
// needs its `wake` method, too. (Lesson 196)
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        todo!()
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    todo!()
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
        todo!()
    }

    fn run_all(&mut self) {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_lookup() {
    assert_eq!(run(basket_price(&["tea", "cake", "tea"])), Ok(11));
    assert_eq!(run(basket_price(&["tea", "car", "bus"])), Err(String::from("no price for car")));
    assert_eq!(run(basket_price(&[])), Ok(0));
}

#[test]
fn c02_count_polls() {
    assert_eq!(count_polls(async { 5 }), (5, 1));
    let mut left = 3;
    let slow = std::future::poll_fn(move |_| {
        if left == 0 {
            return Poll::Ready("done");
        }
        left -= 1;
        Poll::Pending
    });
    assert_eq!(count_polls(slow), ("done", 4));
}

#[test]
fn c03_yield_now() {
    struct CountWakes(std::sync::atomic::AtomicU32);
    impl Wake for CountWakes {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }
    let wakes = Arc::new(CountWakes(Default::default()));
    let waker = Arc::clone(&wakes).into();
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(YieldNow::default());
    assert_eq!(future.as_mut().poll(&mut context), Poll::Pending);
    assert_eq!(wakes.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(future.as_mut().poll(&mut context), Poll::Ready(()));
}

#[test]
fn c04_join_two() {
    fn pauses(times: u32, value: i32, log: Rc<RefCell<Vec<i32>>>) -> impl Future<Output = i32> {
        let mut left = times;
        std::future::poll_fn(move |context| {
            log.borrow_mut().push(value);
            if left == 0 {
                return Poll::Ready(value);
            }
            left -= 1;
            context.waker().wake_by_ref();
            Poll::Pending
        })
    }
    let log = Rc::new(RefCell::new(Vec::new()));
    let joined = Join::new(pauses(1, 10, Rc::clone(&log)), pauses(3, 20, Rc::clone(&log)));
    assert_eq!(run(joined), (10, 20));
    assert_eq!(*log.borrow(), [10, 20, 10, 20, 20, 20]);
}

#[test]
fn c05_wake() {
    assert_eq!(block_on(async { 1 + 1 }), 2);
    // Ready after 40 ms; a helper thread calls the waker.
    let start = std::time::Instant::now();
    let mut polls = 0;
    let timer = std::future::poll_fn(|context| {
        polls += 1;
        if start.elapsed().as_millis() >= 40 {
            return Poll::Ready(());
        }
        let waker = context.waker().clone();
        thread::spawn(move || {
            thread::sleep(std::time::Duration::from_millis(45));
            waker.wake();
        });
        Poll::Pending
    });
    block_on(timer);
    assert!(polls < 10, "polled {polls} times: the thread should sleep in between");
}

#[test]
fn c06_task_queue() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut tasks = Tasks::default();
    for name in ["a", "b"] {
        let log = Rc::clone(&log);
        tasks.spawn(async move {
            for i in 1..=2 {
                log.borrow_mut().push(format!("{name}{i}"));
                let mut paused = false;
                std::future::poll_fn(|_| {
                    if std::mem::replace(&mut paused, true) { Poll::Ready(()) } else { Poll::Pending }
                })
                .await;
            }
        });
    }
    tasks.run_all();
    assert_eq!(*log.borrow(), ["a1", "b1", "a2", "b2"]);
    assert!(tasks.queue.is_empty());
}
