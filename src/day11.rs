use std::collections::HashSet;

pub fn solve(input: String) {
    let instructions = parse_instructions(input);

    task1(&instructions);
    task2(&instructions);
}

fn task1(instructions: &Vec<(Option<CmpOp>, Op)>) {
    let mut task1_res = 2026;

    for instruction in instructions {
        task1_res = apply_instruction(instruction.clone(), task1_res);
    }
    println!("Task 1: {}", task1_res);
}

fn task2(instructions: &Vec<(Option<CmpOp>, Op)>) {
    let starts = find_start_values(instructions, 2026);
    println!("Task 2: {}", starts.len());
}

fn find_start_values(instructions: &Vec<(Option<CmpOp>, Op)>, target: isize) -> HashSet<isize> {
    let mut frontier: HashSet<isize> = HashSet::from([target]);

    for instruction in instructions.iter().rev() {
        let mut next = HashSet::new();
        for &val in &frontier {
            next.extend(predecessors(*instruction, val));
        }
        frontier = next;
        if frontier.is_empty() {
            break;
        }
    }
    frontier
}

fn predecessors(instruction: (Option<CmpOp>, Op), val: isize) -> Vec<isize> {
    let inverted = invert_op(instruction.1, val);
    match instruction.0 {
        None => vec![inverted],
        Some(cmp) => {
            let mut res = Vec::with_capacity(2);
            if !evaluate_cmp(cmp, val) {
                res.push(val);
            }
            if evaluate_cmp(cmp, inverted) {
                res.push(inverted);
            }
            res
        }
    }
}

fn invert_op(op: Op, val: isize) -> isize {
    match op {
        // acc + v = val  =>  acc = val - v
        Op::Add(v) => val - v,
        // v - acc = val  =>  acc = v - val
        Op::Sub(v) => v - val,
    }
}

fn apply_instruction(instruction: (Option<CmpOp>, Op), acc_val: isize) -> isize {
    if let Some(cmp) = instruction.0 {
        if evaluate_cmp(cmp, acc_val) {
            return evaluate_op(instruction.1, acc_val);
        }
        return acc_val;
    } else {
        return evaluate_op(instruction.1, acc_val);
    }
}

fn evaluate_cmp(op: CmpOp, val: isize) -> bool {
    match op {
        CmpOp::Gt(cmp_val) => val > cmp_val,
        CmpOp::Lt(cmp_val) => val < cmp_val,
    }
}

fn evaluate_op(op: Op, acc_val: isize) -> isize {
    match op {
        Op::Add(val) => acc_val + val,
        Op::Sub(val) => val - acc_val,
    }
}

fn parse_instructions(input: String) -> Vec<(Option<CmpOp>, Op)> {
    input
        .split("\n")
        .filter(|x| !x.is_empty())
        .map(|instr| {
            if instr.contains("if") {
                let spl = instr.split_once(" if ").unwrap();
                (Some(parse_if_instr(spl.1)), parse_acc_instr(spl.0))
            } else {
                (None, parse_acc_instr(instr))
            }
        })
        .collect()
}

fn parse_if_instr(instruction: &str) -> CmpOp {
    if instruction.contains(" > ") {
        let (_, num) = instruction.split_once(" > ").unwrap();
        CmpOp::Gt(num.parse().unwrap())
    } else {
        let (_, num) = instruction.split_once(" < ").unwrap();
        CmpOp::Lt(num.parse().unwrap())
    }
}

fn parse_acc_instr(instruction: &str) -> Op {
    let stripped = instruction.replace("acc = ", "");
    if stripped.contains(" + ") {
        let (_, num) = stripped.split_once(" + ").unwrap();
        Op::Add(num.parse().unwrap())
    } else {
        let (num, _) = stripped.split_once(" - ").unwrap();
        Op::Sub(num.parse().unwrap())
    }
}

#[derive(Clone, Copy)]
enum Op {
    Add(isize),
    Sub(isize),
}

#[derive(Clone, Copy)]
enum CmpOp {
    Lt(isize),
    Gt(isize),
}
