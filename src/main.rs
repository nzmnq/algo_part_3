const N: usize = 39;

fn print_array(arr: &[f64; N]) {
    println!("Масив ({} елементів):", N);
    for (i, &val) in arr.iter().enumerate() {
        print!("[{:2}] {:>6.2}  ", i, val);
        if (i + 1) % 5 == 0 || i + 1 == N {
            println!();
        }
    }
}

fn find_min_negative(arr: &[f64; N]) -> Option<(usize, f64)> {
    let mut min_val: Option<f64> = None;
    let mut min_idx: Option<usize> = None;

    for (i, &val) in arr.iter().enumerate() {
        if val < 0.0 {
            match min_val {
                None => {
                    min_val = Some(val);
                    min_idx = Some(i);
                }
                Some(current_min) => {
                    if val < current_min {
                        min_val = Some(val);
                        min_idx = Some(i);
                    }
                }
            }
        }
    }

    match (min_idx, min_val) {
        (Some(idx), Some(val)) => Some((idx, val)),
        _ => None,
    }
}

fn find_max_positive(arr: &[f64; N]) -> Option<(usize, f64)> {
    let mut max_val: Option<f64> = None;
    let mut max_idx: Option<usize> = None;

    for (i, &val) in arr.iter().enumerate() {
        if val > 0.0 {
            match max_val {
                None => {
                    max_val = Some(val);
                    max_idx = Some(i);
                }
                Some(current_max) => {
                    if val > current_max {
                        max_val = Some(val);
                        max_idx = Some(i);
                    }
                }
            }
        }
    }

    match (max_idx, max_val) {
        (Some(idx), Some(val)) => Some((idx, val)),
        _ => None,
    }
}

fn sum_fourth_powers_between(arr: &[f64; N], idx1: usize, idx2: usize) -> f64 {
    let start = idx1.min(idx2) + 1;
    let end = idx1.max(idx2);

    if start >= end {
        println!("Між заданими елементами немає інших елементів.");
        return 0.0;
    }

    let mut sum: f64 = 0.0;
    for i in start..end {
        sum += arr[i].powi(4);
    }
    sum
}

fn main() {
    let arr: [f64; N] = [
         5.2,  -3.1,   8.4, -12.0,   0.5,
        -7.8,  14.2,  -1.9, -24.5,   2.0,
        -1.5,   3.0,  -2.0,   1.0,  -0.5,
         2.5,  -3.0,   1.2,  -2.2,   3.1,
        -1.8,   2.4,  35.8,  -8.4,  11.2,
       -15.3,   6.7,  -4.2,  19.5, -18.7,
         7.3, -10.6,  12.8,  -2.4,   9.1,
        -6.5,  16.0,  -5.5,   4.8,
    ];

    print_array(&arr);

    let min_neg = find_min_negative(&arr);
    let max_pos = find_max_positive(&arr);

    match (min_neg, max_pos) {
        (Some((neg_idx, neg_val)), Some((pos_idx, pos_val))) => {
            println!("Найменший від'ємний елемент: arr[{}] = {:.2}", neg_idx, neg_val);
            println!("Найбільший додатний елемент: arr[{}] = {:.2}", pos_idx, pos_val);
            let sum = sum_fourth_powers_between(&arr, neg_idx, pos_idx);
            println!("Сума четвертих степенів елементів між ними: {:.4}", sum);
        }
        (None, _) => {
            println!("Помилка: у масиві відсутні від'ємні елементи.");
        }
        (_, None) => {
            println!("Помилка: у масиві відсутні додатні елементи.");
        }
    }
}
