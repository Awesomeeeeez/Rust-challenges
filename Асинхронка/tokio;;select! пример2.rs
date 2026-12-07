use reqwest;
use tokio::time::{sleep, Duration};

async fn fetch_from_server(server: &str) -> Result<String, reqwest::Error> {
    println!("Запрашиваем данные с сервера {}", server);

    // Имитируем разную скорость серверов
    match server {
        "server1" => sleep(Duration::from_secs(3)).await,
        "server2" => sleep(Duration::from_secs(1)).await,
        "server3" => sleep(Duration::from_secs(2)).await,
        _ => {}
    }

    Ok(format!("Данные с {}", server))
}

#[tokio::main]
async fn main() {
    println!("Запрашиваем данные с нескольких серверов...");

    tokio::select! {
        result = fetch_from_server("server1") => {
            println!("Первым ответил server1: {:?}", result);
        }
        result = fetch_from_server("server2") => {
            println!("Первым ответил server2: {:?}", result);
        }
        result = fetch_from_server("server3") => {
            println!("Первым ответил server3: {:?}", result);
        }
    }
}
