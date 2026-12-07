use std::collections::HashMap;

pub fn solve(input: String) {
    let instructions = parse_instructions(&input);

    task1(&instructions);
}

fn task1(instructions: &HashMap<String, Instruction>) {
    let mut cache = HashMap::new();
    let result = search_for(&"SHOVEL".to_string(), instructions, &mut cache);
    println!("Task 1: {:?}", result);
}

fn search_for(
    id: &String,
    instructions: &HashMap<String, Instruction>,
    cache: &mut HashMap<String, (isize, isize)>,
) -> (isize, isize) {
    if cache.contains_key(id) {
        return *cache.get(id).unwrap();
    }

    let instruction = instructions.get(id).unwrap();
    match instruction {
        Instruction::At(at) => *at,
        Instruction::Between((a, b)) => midpoint(
            search_for(a, instructions, cache),
            search_for(b, instructions, cache),
        ),
        Instruction::From((x, y, point)) => diff((*x, *y), search_for(point, instructions, cache)),
    }
}

fn midpoint(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    let mx = (a.0 + b.0) / 2;
    let my = (a.1 + b.1) / 2;
    (mx, my)
}

fn diff(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (b.0 + a.0, b.1 + a.1)
}

enum Instruction {
    Between((String, String)),
    At((isize, isize)),
    From((isize, isize, String)),
}

fn parse_instructions(input: &String) -> HashMap<String, Instruction> {
    let mut mapping: HashMap<String, Instruction> = HashMap::new();

    let lines: Vec<&str> = input.split("\n").filter(|x| !x.is_empty()).collect();
    for line in lines {
        if line.contains("at") {
            let spl: Vec<&str> = line.split(" ").collect();
            let cords: Vec<isize> = spl[3].split(",").map(|x| x.parse().unwrap()).collect();
            let instr = Instruction::At((cords[0], cords[1]));
            mapping.insert(spl[0].parse().unwrap(), instr);
        } else if line.contains("from") {
            let spl: Vec<&str> = line.split(" ").collect();
            let cords: Vec<isize> = spl[2].split(",").map(|x| x.parse().unwrap()).collect();
            let instr = Instruction::From((cords[0], cords[1], spl[4].parse().unwrap()));
            mapping.insert(spl[0].parse().unwrap(), instr);
        } else if line.contains("between") {
            let spl: Vec<&str> = line.split(" ").collect();
            let instr = Instruction::Between((spl[3].parse().unwrap(), spl[5].parse().unwrap()));
            mapping.insert(spl[0].parse().unwrap(), instr);
        }
    }

    mapping
}
