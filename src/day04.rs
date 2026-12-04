pub fn solve(input: String) {
    let barcodes: Vec<String> = input
        .split("\n")
        .filter(|x| !x.is_empty())
        .map(|x| x.to_string())
        .collect();

    let mut total = 0;
    for barcode in &barcodes {
        let n = shortest_find_solution_for_barcode(barcode.clone());
        total += n;
    }
    println!("Task 1: {}", total);

    println!(
        "Task 2: {}",
        shortest_find_solution_for_barcode(barcodes.join(""))
    )
}

fn shortest_find_solution_for_barcode(code: String) -> usize {
    let code_vec: Vec<char> = code.chars().collect();
    let mut instruction_set: Vec<char> = vec![];

    loop {
        let next_char = code_vec[instruction_set.len()];
        instruction_set.push(next_char);

        let candidate = resolve_wildcards(&code_vec, &instruction_set);

        if can_be_fully_propagated(&code_vec, &candidate) {
            return candidate.len();
        }
    }
}

fn resolve_wildcards(code_vec: &Vec<char>, instruction_set: &Vec<char>) -> Vec<char> {
    let p = instruction_set.len();
    instruction_set
        .iter()
        .enumerate()
        .map(|(k, &c)| {
            if c != '?' {
                c
            } else {
                code_vec
                    .iter()
                    .skip(k)
                    .step_by(p)
                    .find(|&&x| x != '?')
                    .copied()
                    .unwrap_or('r')
            }
        })
        .collect()
}

fn can_be_fully_propagated(code_vec: &Vec<char>, instruction_set: &Vec<char>) -> bool {
    for i in 0..code_vec.len() {
        if code_vec[i] != instruction_set[i % instruction_set.len()] && code_vec[i] != '?' {
            return false;
        }
    }
    true
}
