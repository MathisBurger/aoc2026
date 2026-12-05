use std::collections::{HashMap, HashSet};

pub fn solve(input: String) {
    let instructions: Vec<String> = input
        .split(" ")
        .map(|x| x.replace("\n", ""))
        .map(|x| x.to_string())
        .collect();

    let handler = InstructionHandler::compile(&instructions);
    let task = Task {
        instruction_handler: handler,
    };
    task.task1(&instructions);
    task.task2(&instructions);
}

struct Task {
    instruction_handler: InstructionHandler,
}

impl Task {
    fn task1(&self, instructions: &Vec<String>) {
        let mut set: HashSet<usize> = HashSet::new();
        self.find_possible_task1(0, instructions, 3, &mut set);

        let result: usize = set.iter().sum();
        println!("Task 1: {}", result);
    }

    fn task2(&self, instructions: &Vec<String>) {
        let mut set: HashSet<usize> = HashSet::new();
        self.find_possible_task2(0, instructions, &mut set);

        let result: usize = set.iter().sum();
        println!("Task 2: {}", result);
    }

    fn find_possible_task1(
        &self,
        start: usize,
        instructions: &Vec<String>,
        ops_left: usize,
        found: &mut HashSet<usize>,
    ) {
        if ops_left == 0 {
            return;
        }

        for instruction in instructions {
            let result = self.instruction_handler.evaluate(instruction, start);
            if result != 0 {
                found.insert(result);
                self.find_possible_task1(result, instructions, ops_left - 1, found);
            }
        }
    }

    fn find_possible_task2(
        &self,
        start: usize,
        instructions: &Vec<String>,
        found: &mut HashSet<usize>,
    ) {
        for instruction in instructions {
            let result = self.instruction_handler.evaluate(instruction, start);
            if !found.contains(&result) && result < 10_000 {
                found.insert(result);
                self.find_possible_task2(result, instructions, found);
            }
        }
    }
}

type Op = Box<dyn Fn(usize) -> usize>;

struct InstructionHandler {
    instruction_mapping: HashMap<String, Op>,
}

impl InstructionHandler {
    pub fn evaluate(&self, instruction: &String, number: usize) -> usize {
        self.instruction_mapping.get(instruction).unwrap()(number)
    }

    pub fn compile(instructions: &Vec<String>) -> InstructionHandler {
        let mut map: HashMap<String, Op> = HashMap::new();

        for instruction in instructions {
            map.insert(
                instruction.clone(),
                InstructionHandler::compile_instruction(instruction).unwrap(),
            );
        }

        InstructionHandler {
            instruction_mapping: map,
        }
    }

    fn compile_instruction(instr: &String) -> Result<Op, String> {
        let s = instr
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("not an instruction: {instr}"))?;
        let num = |t: &str| t.parse::<usize>().map_err(|e| format!("{instr}: {e}"));

        let op: Op = if s == "bksp" {
            Box::new(|n| n / 10)
        } else if s == "oct" {
            Box::new(|n| format!("{n:o}").parse().unwrap())
        } else if let Some(k) = s.strip_prefix('*') {
            let k = num(k)?;
            Box::new(move |n| n * k)
        } else if let Some(k) = s.strip_prefix('/') {
            let k = num(k)?;
            Box::new(move |n| n / k)
        } else if let Some((from, to)) = s.split_once("->") {
            let (from, to) = (from.to_owned(), to.to_owned());
            Box::new(move |n| n.to_string().replace(&from, &to).parse().unwrap())
        } else {
            let k = num(s)?;
            let shift = 10usize.pow(s.len() as u32);
            Box::new(move |n| n * shift + k)
        };
        Ok(op)
    }
}
