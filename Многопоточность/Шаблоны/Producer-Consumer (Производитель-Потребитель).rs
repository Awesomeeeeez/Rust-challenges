use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    // Производитель
    let producer = thread::spawn(move || {
        let tasks = vec!["задача 1", "задача 2", "задача 3", "задача 4"];

        for task in tasks {
            println!("[Производитель] Создаю: {}", task);
            tx.send(task).unwrap();
            thread::sleep(Duration::from_millis(100));
        }

        println!("[Производитель] Все задачи отправлены");
        // tx уничтожается здесь, канал закрывается
    });

    // Потребитель
    let consumer = thread::spawn(move || {
        for task in rx {
            println!("[Потребитель] Обрабатываю: {}", task);
            thread::sleep(Duration::from_millis(200)); // Обработка медленнее
            println!("[Потребитель] Завершено: {}", task);
        }

        println!("[Потребитель] Канал закрыт, завершаюсь");
    });

    producer.join().unwrap();
    consumer.join().unwrap();
}
