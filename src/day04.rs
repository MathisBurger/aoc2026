use std::{collections::HashMap, vec};

pub fn solve(input: String) {
    let barcodes: Vec<String> = input
        .split("\n")
        .filter(|x| !x.is_empty())
        .map(|x| x.to_string())
        .collect();

    for barcode in barcodes {
        println!("{}", shortest_find_solution_for_barcode(barcode));
    }
}

fn shortest_find_solution_for_barcode(code: String) -> usize {
    let code_vec: Vec<char> = code.chars().collect();
    let mut instruction_set: Vec<char> = vec![];

    let allowed_instructions: Vec<char> = code_vec
        .iter()
        .filter(|x| **x != '?')
        .map(|c| c.clone())
        .collect();

    loop {
        let next_char = code_vec.get(instruction_set.len()).unwrap().clone();
        if next_char != '?' {
            instruction_set.push(next_char);
            if can_be_fully_propagated(&code_vec, &instruction_set) {
                println!("{:?}", instruction_set);
                return instruction_set.len();
            }
        } else {
            instruction_set.push(find_eligable_instruction(
                &code_vec,
                &instruction_set,
                &allowed_instructions,
            ));
        }
    }
}

fn find_eligable_instruction(
    code_vec: &Vec<char>,
    instruction_set: &Vec<char>,
    allowed_instructions: &Vec<char>,
) -> char {
    let mut shortest_mapping: HashMap<usize, char> = HashMap::new();
    for instruction in allowed_instructions {
        let mut extended = vec![];
        extended.extend(instruction_set);
        extended.push(*instruction);

        if can_be_fully_propagated(code_vec, &extended) {
            return *instruction;
        }
        shortest_mapping.insert(
            get_shortest_possible_sequence_for_partial_seq(code_vec, &extended),
            *instruction,
        );
    }

    let mut entry_vec: Vec<(&usize, &char)> = shortest_mapping.iter().collect();
    entry_vec.sort_by(|a, b| a.0.cmp(b.0));

    return *entry_vec.get(0).unwrap().1;
}

fn get_shortest_possible_sequence_for_partial_seq(
    code_vec: &Vec<char>,
    instruction_set: &Vec<char>,
) -> usize {
    let mut margin: usize = 1;
    loop {
        if can_be_partially_propagated(code_vec, instruction_set, margin) {
            return margin;
        }
        margin += 1;
    }
}

fn can_be_partially_propagated(
    code_vec: &Vec<char>,
    instruction_set: &Vec<char>,
    margin: usize,
) -> bool {
    for i in 0..code_vec.len() {
        if i % (instruction_set.len() + margin) >= instruction_set.len() {
            continue;
        }
        if code_vec.get(i).unwrap() != instruction_set.get(i % instruction_set.len()).unwrap()
            && *code_vec.get(i).unwrap() != '?'
        {
            return false;
        }
    }
    return true;
}

fn can_be_fully_propagated(code_vec: &Vec<char>, instruction_set: &Vec<char>) -> bool {
    for i in 0..code_vec.len() {
        if code_vec.get(i).unwrap() != instruction_set.get(i % instruction_set.len()).unwrap()
            && *code_vec.get(i).unwrap() != '?'
        {
            return false;
        }
    }
    return true;
}
