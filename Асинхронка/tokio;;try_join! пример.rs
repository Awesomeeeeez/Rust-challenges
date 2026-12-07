async fn fallible_task(name: &str, should_fail: bool) -> Result<String, &'static str> {
    sleep(Duration::from_secs(1)).await;

    if should_fail {
        Err("Задача завершилась с ошибкой")
    } else {
        Ok(format!("Задача {} успешно завершена", name))
    }
}

#[tokio::main]
async fn main() {
    // Если любая задача завершится ошибкой, весь try_join! вернет ошибку
    match tokio::try_join!(
        fallible_task("A", false),
        fallible_task("B", false),
        fallible_task("C", false)
    ) {
        Ok((result_a, result_b, result_c)) => {
            println!("Все успешно:");
            println!("  {}", result_a);
            println!("  {}", result_b);
            println!("  {}", result_c);
        }
        Err(error) => {
            println!("Одна из задач завершилась ошибкой: {}", error);
        }
    }
}
