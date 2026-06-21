/* PART 1a - The core problem blocking

use std::{thread, time::Duration};

fn slow_task(name: &str) {
    println!("{} starting", name);
    thread::sleep(Duration::from_secs(2));
    println!("{} done", name);
}

fn main() {
    slow_task("Task A");
    slow_task("Task B");
}

*/

// =========================================================

/* PART 1b - The core problem blocking
use tokio::time::{Duration, sleep};

async fn slow_task(name: &str) {
    println!("{} starting", name);
    sleep(Duration::from_secs(2)).await;
    println!("{} done", name);
}

#[tokio::main]
async fn main() {
    let a = slow_task("Task A");
    let b = slow_task("Task B");

    tokio::join!(a, b);
}
*/

// ====================================================

/* PART 2 - What `async` and `.await` ACTUALLY do
async fn say_hi() {
    println!("hi");
}

#[tokio::main]
async fn main() {
    let future = say_hi();
    println!("created the future");
    future.await;
}
*/

// ===============================================

/* PART 3: `tokio::spawn` done correctly, with a JoinHandle */

use tokio::time::{Duration, sleep};

async fn slow_task(name: &str) {
    println!("{} starting", name);
    sleep(Duration::from_secs(2)).await;
    println!("{} done", name);
}

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(slow_task("Background Task"));

    println!("main is doing other things...");
    sleep(Duration::from_millis(500)).await;
    println!("main still working...");

    handle.await.unwrap();
    println!("main finished");
}
