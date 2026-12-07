use std::sync::mpsc;
use std::thread;

// Имитация данных
struct Image {
    name: String,
    stage: String,
}

fn main() {
    // Каналы между стадиями
    let (load_tx, load_rx) = mpsc::channel();
    let (resize_tx, resize_rx) = mpsc::channel();
    let (watermark_tx, watermark_rx) = mpsc::channel();

    // Стадия 1: Загрузка
    let loader = thread::spawn(move || {
        for img in load_rx {
            let mut img: Image = img;
            println!("[Загрузка] {}", img.name);
            img.stage = "загружено".to_string();
            thread::sleep(std::time::Duration::from_millis(100));
            resize_tx.send(img).unwrap();
        }
    });

    // Стадия 2: Изменение размера
    let resizer = thread::spawn(move || {
        for img in resize_rx {
            let mut img: Image = img;
            println!("[Ресайз] {}", img.name);
            img.stage = "изменён размер".to_string();
            thread::sleep(std::time::Duration::from_millis(150));
            watermark_tx.send(img).unwrap();
        }
    });

    // Стадия 3: Водяной знак и сохранение
    let saver = thread::spawn(move || {
        for img in watermark_rx {
            let mut img: Image = img;
            println!("[Сохранение] {}", img.name);
            img.stage = "готово".to_string();
            thread::sleep(std::time::Duration::from_millis(80));
            println!("[Готово] {} — {}", img.name, img.stage);
        }
    });

    // Отправляем изображения в конвейер
    for i in 1..=5 {
        load_tx.send(Image {
            name: format!("image_{}.jpg", i),
            stage: "новое".to_string(),
        }).unwrap();
    }

    // Закрываем входной канал
    drop(load_tx);

    // Ждём завершения всех стадий
    loader.join().unwrap();
    resizer.join().unwrap();
    saver.join().unwrap();
}
