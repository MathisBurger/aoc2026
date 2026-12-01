use std::collections::HashMap;

pub fn solve(input: String) {
    let numbers: Vec<u64> = input
        .split("\n")
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<u64>().unwrap())
        .collect();

    let mut hmap: HashMap<u64, u64> = HashMap::new();

    for number in numbers {
        *hmap.entry(number).or_default() += 1;
    }

    let mut entries: Vec<(&u64, &u64)> = hmap.iter().collect();
    entries.sort_by(|a, b| a.1.cmp(b.1));
    let task1_res: u64 = entries.iter().rev().take(3).map(|x| *x.0 as u64).product();
    println!("Task 1: {:?}", task1_res);

    let task2_res: u64 = entries.iter().take(3).map(|x| *x.0 as u64).product();
    println!("Task 2: {:?}", task2_res);
}
