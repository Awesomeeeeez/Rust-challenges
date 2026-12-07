use std::sync::{mpsc, Arc, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<thread::JoinHandle<()>>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    fn new(size: usize) -> Self {
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            let receiver = Arc::clone(&receiver);

            let worker = thread::spawn(move || {
                loop {
                    // Получаем задачу из очереди
                    let job = {
                        let lock = receiver.lock().unwrap();
                        lock.recv()
                    };

                    match job {
                        Ok(job) => {
                            println!("Рабочий {} получил задачу", id);
                            job();
                        }
                        Err(_) => {
                            println!("Рабочий {} завершается", id);
                            break;
                        }
                    }
                }
            });

            workers.push(worker);
        }

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // Закрываем канал
        drop(self.sender.take());

        // Ждём завершения всех рабочих
        for worker in self.workers.drain(..) {
            worker.join().unwrap();
        }
    }
}

fn main() {
    let pool = ThreadPool::new(4);

    for i in 0..8 {
        pool.execute(move || {
            println!("Задача {} выполняется", i);
            thread::sleep(std::time::Duration::from_millis(500));
            println!("Задача {} завершена", i);
        });
    }

    println!("Все задачи отправлены");
    // При уничтожении pool дождётся завершения всех задач
}
