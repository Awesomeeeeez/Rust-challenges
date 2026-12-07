use tokio::time::{timeout, Duration, sleep};

async fn long_running_task() -> String {
    sleep(Duration::from_secs(10)).await; // Долгая задача
    "Задача завершена".to_string()
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_secs(3), long_running_task()).await {
        Ok(result) => println!("Получили результат: {}", result),
        Err(_) => println!("Задача превысила лимит времени в 3 секунды"),
    }
}
