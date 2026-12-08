pub fn solve(input: String) {
    let spl: Vec<&str> = input.split("\n").filter(|x| !x.is_empty()).collect();
    let seed = spl[0].split_once(": ").unwrap().1.to_string();
    let start: usize = spl[1].split_once(": ").unwrap().1.parse().unwrap();
    let length: usize = spl[2].split_once(": ").unwrap().1.parse().unwrap();

    task1(&seed, start, length);
    task2(&seed, start, length);
    task2(&seed, start + 100000000000000, length);
}

fn task1(seed: &String, start: usize, length: usize) {
    let mut final_str = seed.to_string();
    let mut n = 1;

    while final_str.len() < start + length {
        let mut chars: Vec<char> = final_str.chars().skip(n - 1).take(n).collect();
        chars.reverse();
        let add: String = chars.into_iter().collect();
        if add.is_empty() {
            break;
        }
        final_str.push_str(&add);
        n += 1;
    }

    let res: String = final_str.chars().skip(start - 1).take(length).collect();
    println!("Task 1: {}", res);
}

fn char_at(seed: &[u8], mut p: usize) -> u8 {
    let seed_len = seed.len();
    while p >= seed_len {
        let d = p - seed_len;
        let mut n = ((2 * d) as f64).sqrt() as usize + 1;
        while n * (n - 1) / 2 > d {
            n -= 1;
        }
        while (n + 1) * n / 2 <= d {
            n += 1;
        }
        let k = d - n * (n - 1) / 2;
        p = 2 * n - 2 - k;
    }
    seed[p as usize]
}

fn task2(seed: &String, start: usize, length: usize) {
    let bytes = seed.as_bytes();
    let res: String = (0..length)
        .map(|i| char_at(bytes, start - 1 + i) as char)
        .collect();
    println!("Task 2: {}", res);
}
