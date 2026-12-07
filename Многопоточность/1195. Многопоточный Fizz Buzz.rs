use std::{println, sync::{Arc, Condvar, Mutex}, thread};

struct FizzBuzz {
    n: usize,
    cur: Mutex<usize>,
    cvar: Condvar,
}

impl FizzBuzz {
    fn new(n: usize) -> Self {
        Self {
            n,
            cur: Mutex::new(1),
            cvar: Condvar::new(),
        }
    }

    fn fizz(&self) {
        loop {
            let mut cur = self.cur.lock().unwrap();

            while *cur <= self.n && !(*cur % 3 == 0 && *cur % 5 != 0) {
                cur = self.cvar.wait(cur).unwrap();
            }

            if *cur > self.n {
                break;
            }

            println!("fizz");
            *cur += 1;
            self.cvar.notify_all();
        }
    }

    fn buzz(&self) {
        loop {
            let mut cur = self.cur.lock().unwrap();

            while *cur <= self.n && !(*cur % 5 == 0 && *cur % 3 != 0) {
                cur = self.cvar.wait(cur).unwrap();
            }

            if *cur > self.n {
                break;
            }

            println!("buzz");
            *cur += 1;
            self.cvar.notify_all();
        }
    }

    fn fizzbuzz(&self) {
        loop {
            let mut cur = self.cur.lock().unwrap();

            while *cur <= self.n && !(*cur % 3 == 0 && *cur % 5 == 0) {
                cur = self.cvar.wait(cur).unwrap();
            }

            if *cur > self.n {
                break;
            }

            println!("fizzbuzz");
            *cur += 1;
            self.cvar.notify_all();
        }
    }

    fn number(&self) {
        loop {
            let mut cur = self.cur.lock().unwrap();

            while *cur <= self.n && !(*cur % 3 != 0 && *cur % 5 != 0) {
                cur = self.cvar.wait(cur).unwrap();
            }

            if *cur > self.n {
                break;
            }

            println!("{}", *cur);
            *cur += 1;
            self.cvar.notify_all();
        }
    }
}

fn main() {
    let a = Arc::new(FizzBuzz::new(15));
    let mut hendlers = Vec::new();

    let new_a = Arc::clone(&a);
    let t = thread::spawn(move || new_a.fizz());
    hendlers.push(t);

    let new_a = Arc::clone(&a);
    let t = thread::spawn(move || new_a.buzz());
    hendlers.push(t);

    let new_a = Arc::clone(&a);
    let t = thread::spawn(move || new_a.fizzbuzz());
    hendlers.push(t);

    let new_a = Arc::clone(&a);
    let t = thread::spawn(move || new_a.number());
    hendlers.push(t);

    for hendler in hendlers {
        hendler.join().unwrap();
    }
}