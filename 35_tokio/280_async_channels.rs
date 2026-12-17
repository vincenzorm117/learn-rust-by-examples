// 280: Channels between tasks
//
// tokio has channels that await instead of block:
//
// mpsc       many senders, one receiver; bounded, so send waits when full
// oneshot    exactly one value, often used for a reply
// broadcast  every receiver gets every message
// watch      receivers see only the latest value
//
// A common pattern combines them into an "actor": one task owns some state,
// and others send it commands, with a oneshot sender inside when they want
// an answer. No Mutex is needed, because only the actor touches the state.
//
// Run: ./run 280

use tokio::sync::{broadcast, mpsc, oneshot};

enum Command {
    Deposit(u64),
    Withdraw(u64, oneshot::Sender<Result<u64, String>>),
    Balance(oneshot::Sender<u64>),
}

// The actor: owns the balance and handles commands one at a time.
async fn bank(mut commands: mpsc::Receiver<Command>) {
    let mut balance = 0;
    while let Some(command) = commands.recv().await {
        match command {
            Command::Deposit(amount) => balance += amount,
            Command::Withdraw(amount, reply) => {
                let result = if amount <= balance {
                    balance -= amount;
                    Ok(balance)
                } else {
                    Err(format!("only {balance} left"))
                };
                let _ = reply.send(result); // the asker may have given up
            }
            Command::Balance(reply) => {
                let _ = reply.send(balance);
            }
        }
    }
    println!("bank: every sender is gone, closing");
}

#[tokio::main]
async fn main() {
    let (sender, receiver) = mpsc::channel(16);
    let actor = tokio::spawn(bank(receiver));

    // Ten tasks deposit at the same time.
    let mut tasks = Vec::new();
    for i in 1..=10 {
        let sender = sender.clone();
        tasks.push(tokio::spawn(async move { sender.send(Command::Deposit(i)).await.unwrap() }));
    }
    for task in tasks {
        task.await.unwrap();
    }

    let (reply, answer) = oneshot::channel();
    sender.send(Command::Balance(reply)).await.unwrap();
    println!("balance: {}", answer.await.unwrap());

    for amount in [50, 10] {
        let (reply, answer) = oneshot::channel();
        sender.send(Command::Withdraw(amount, reply)).await.unwrap();
        println!("withdraw {amount}: {:?}", answer.await.unwrap());
    }
    drop(sender);
    actor.await.unwrap();

    // broadcast: every subscriber gets a copy.
    let (news, _) = broadcast::channel(8);
    let mut listeners = Vec::new();
    for name in ["ana", "bo"] {
        let mut subscription = news.subscribe();
        listeners.push(tokio::spawn(async move {
            while let Ok(message) = subscription.recv().await {
                println!("{name} heard {message}");
            }
        }));
    }
    news.send("rain later").unwrap();
    news.send("sun tomorrow").unwrap();
    drop(news); // closes the channel: recv answers Err, and the loops end
    for listener in listeners {
        listener.await.unwrap();
    }
}

// TRY IT: add a Command::Transfer to a second bank actor, and think about
// what happens if the second bank has closed.
