/* PART 1: The problem: ownership and sharing dont mix naturally

fn main() {
    let mut counter = 0;

    let task_a = || {
        counter += 1;
    };

    let task_b = || {
        counter += 1;
    };

    task_a();
    task_b();

    println!("Final: {}", counter);
}
*/

// -----------------------------------------

/*
use std::sync::{Arc, Mutex};

fn main() {
    let counter = Arc::new(Mutex::new(0));

    let counter_a = Arc::clone(&counter);
    let task_a = move || {
        let mut num = counter_a.lock().unwrap();
        *num += 1;
    };

    let counter_b = Arc::clone(&counter);
    let task_b = move || {
        let mut num = counter_b.lock().unwrap();
        *num += 1;
    };

    task_a();
    task_b();

    println!("Final: {}", *counter.lock().unwrap());
}
*/

// ================================================================

/* PART 2 - Broadcast Channels (the SSE piece) */

use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, _rx) = broadcast::channel(16);

    let mut rx1 = tx.subscribe();
    let mut rx2 = tx.subscribe();

    tokio::spawn(async move {
        while let Ok(msg) = rx1.recv().await {
            println!("Listener 1 got: {}", msg);
        }
    });

    tokio::spawn(async move {
        while let Ok(msg) = rx2.recv().await {
            println!("Listener 2 got: {}", msg);
        }
    });

    tx.send("Job 1: pending".to_string()).unwrap();
    tx.send("Job 1: processing".to_string()).unwrap();
    tx.send("Job 1: done".to_string()).unwrap();

    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
}
