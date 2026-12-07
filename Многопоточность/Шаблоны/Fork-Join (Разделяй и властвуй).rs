use std::thread;

fn parallel_sum(numbers: &[i32]) -> i32 {
    // Базовый случай: маленький массив считаем последовательно
    if numbers.len() <= 1000 {
        return numbers.iter().sum();
    }

    // Разбиваем на две части
    let mid = numbers.len() / 2;
    let (left, right) = numbers.split_at(mid);

    // Fork: запускаем вычисление левой части в отдельном потоке
    let left_handle = thread::scope(|s| {
        let left_thread = s.spawn(|| parallel_sum(left));

        // Правую часть считаем в текущем потоке
        let right_sum = parallel_sum(right);

        // Join: ждём левую часть и объединяем
        let left_sum = left_thread.join().unwrap();

        left_sum + right_sum
    });

    left_handle
}

fn main() {
    let numbers: Vec<i32> = (1..=100_000).collect();

    let sum = parallel_sum(&numbers);

    println!("Сумма: {}", sum);
}
