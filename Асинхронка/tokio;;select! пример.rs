use std::println;

use tokio::time::{sleep, Duration};

async fn fast_task() -> String {
    sleep(Duration::from_secs(1)).await;
    "Быстрая задача".to_string()
}

async fn slow_task() -> String {
    sleep(Duration::from_secs(5)).await;
    "Медленная задача".to_string()
}

#[tokio::main]
async fn main() {
    tokio::select! {
        result = slow_task() => {
            println!("Завершилась: {}", result);
        }
        result = fast_task() => {
            println!("Завершилась: {}", result);
        }
    }
}
