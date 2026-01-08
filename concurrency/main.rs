// async_tour.rs
// Requires tokio runtime: add `tokio = { version = "1", features = ["full"] }` to Cargo.toml
// Run with: `cargo run`

use tokio::time::{sleep, Duration};
use futures::join;

#[tokio::main]
async fn main() {
    step1_basic_async().await;
    step2_async_return_values().await;
    step3_concurrent_async().await;
    step4_async_trait_example().await;
}

// ------------------------------------------------------------
// STEP 1: Basic async function
// - Async functions return a Future that must be awaited
// ------------------------------------------------------------
async fn step1_basic_async() {
    println!("\nSTEP 1");

    async fn say_hello() {
        println!("Hello async!");
    }

    say_hello().await;
}

// ------------------------------------------------------------
// STEP 2: Async functions returning values
// ------------------------------------------------------------
async fn step2_async_return_values() {
    println!("\nSTEP 2");

    async fn add(x: i32, y: i32) -> i32 {
        x + y
    }

    let sum = add(5, 7).await;
    println!("Sum = {}", sum);
}

// ------------------------------------------------------------
// STEP 3: Running multiple async functions concurrently
// - Using futures::join! macro for parallel execution
// ------------------------------------------------------------
async fn step3_concurrent_async() {
    println!("\nSTEP 3");

    async fn task1() -> &'static str {
        sleep(Duration::from_millis(100)).await;
        "Task1 done"
    }

    async fn task2() -> &'static str {
        sleep(Duration::from_millis(50)).await;
        "Task2 done"
    }

    let (res1, res2) = join!(task1(), task2());
    println!("Results: {}, {}", res1, res2);
}

// ------------------------------------------------------------
// STEP 4: Async trait example
// - Traits cannot have async methods directly; must use workaround
// ------------------------------------------------------------
async fn step4_async_trait_example() {
    println!("\nSTEP 4");

    use async_trait::async_trait;

    #[async_trait]
    trait Fetcher {
        async fn fetch(&self, url: &str) -> String;
    }

    struct HttpClient;

    #[async_trait]
    impl Fetcher for HttpClient {
        async fn fetch(&self, url: &str) -> String {
            sleep(Duration::from_millis(100)).await;
            format!("Fetched content from {}", url)
        }
    }

    let client = HttpClient;
    let content = client.fetch("https://example.com").await;
    println!("{}", content);
}
