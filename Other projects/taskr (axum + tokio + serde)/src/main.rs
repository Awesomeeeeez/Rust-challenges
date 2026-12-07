use crate::state::AppState;

mod models;
mod state;
mod routes;
mod handlers;

#[tokio::main]
async fn main() {
    let state = AppState::new();

    let app = routes::app(state);

    let listener  = 
        match tokio::net::TcpListener::bind("0.0.0.0:3000").await {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Не удалось запустить сервер: {e}");
                return;
            }
        }
    ;
    
    println!("Сервер запущен!");

    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("Работа сервера завершалась с ошибкой: {e}");
    }
}