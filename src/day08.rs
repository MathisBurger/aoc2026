pub fn solve(input: String) {
    let spl: Vec<&str> = input.split("\n").filter(|x| !x.is_empty()).collect();
    let seed = spl[0].split_once(": ").unwrap().1.to_string();
    let start: usize = spl[1].split_once(": ").unwrap().1.parse().unwrap();
    let length: usize = spl[2].split_once(": ").unwrap().1.parse().unwrap();

    task1(&seed, start, length);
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
