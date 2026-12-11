use std::collections::HashMap;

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
    println!("Task 2: {}", count_start_values(instructions, 2026));
}

fn count_start_values(instructions: &Vec<(Option<CmpOp>, Op)>, target: isize) -> usize {
    let mut intervals = HashMap::from([((isize::MIN / 4, isize::MAX / 4), 1)]);

    for &(cmp, op) in instructions {
        let mut next = HashMap::new();
        for ((lo, hi), count) in intervals {
            let (apply, keep) = match cmp {
                None => ((lo, hi), (1, 0)),
                Some(CmpOp::Gt(t)) => ((lo.max(t + 1), hi), (lo, hi.min(t))),
                Some(CmpOp::Lt(t)) => ((lo, hi.min(t - 1)), (lo.max(t), hi)),
            };
            if keep.0 <= keep.1 {
                *next.entry(keep).or_insert(0) += count;
            }
            if apply.0 <= apply.1 {
                let moved = match op {
                    Op::Add(v) => (apply.0 + v, apply.1 + v),
                    Op::Sub(v) => (v - apply.1, v - apply.0),
                };
                *next.entry(moved).or_insert(0) += count;
            }
        }
        intervals = next;
    }

    intervals
        .iter()
        .filter(|&(&(lo, hi), _)| lo <= target && target <= hi)
        .map(|(_, count)| count)
        .sum()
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
