use std::collections::{BTreeMap, HashMap};

pub fn solve(input: String) {
    let instructions = parse_instructions(&input);

    task1(&instructions);

    // Task 2 was really tricky this time. SMT would probably have been the faster way
    // to solve this, but I wanted to find a solution myself.
    task2(&input);
}

fn task1(instructions: &HashMap<String, Instruction>) {
    let mut cache = HashMap::new();
    let result = search_for(&"SHOVEL".to_string(), instructions, &mut cache);
    println!("Task 1: {:?}", result);
}

fn task2(input: &String) {
    let all_instructions = parse_all_instructions(input);
    let result = solve_for(&"X".to_string(), &all_instructions);
    println!("Task 2: {:?}", result);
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

#[derive(Clone)]
struct Equation {
    terms: BTreeMap<String, isize>,
    constant: (isize, isize),
}

impl Equation {
    fn from_line(name: &String, instruction: &Instruction) -> Equation {
        let mut terms = BTreeMap::new();
        let constant;
        match instruction {
            // Y = (x, y)          ->  Y - (x, y) = 0
            Instruction::At((x, y)) => {
                *terms.entry(name.clone()).or_insert(0) += 1;
                constant = (-(*x), -(*y));
            }
            // Y = P + (dx, dy)    ->  Y - P - (dx, dy) = 0
            Instruction::From((dx, dy, point)) => {
                *terms.entry(name.clone()).or_insert(0) += 1;
                *terms.entry(point.clone()).or_insert(0) -= 1;
                constant = (-(*dx), -(*dy));
            }
            // Z = (A + B) / 2     ->  2Z - A - B = 0
            Instruction::Between((a, b)) => {
                *terms.entry(name.clone()).or_insert(0) += 2;
                *terms.entry(a.clone()).or_insert(0) -= 1;
                *terms.entry(b.clone()).or_insert(0) -= 1;
                constant = (0, 0);
            }
        }
        let mut eq = Equation { terms, constant };
        eq.normalize();
        eq
    }

    /// `self = self * f - other * g`, integer-only.
    fn combine(&mut self, f: isize, other: &Equation, g: isize) {
        for v in self.terms.values_mut() {
            *v *= f;
        }
        for (k, v) in &other.terms {
            *self.terms.entry(k.clone()).or_insert(0) -= g * v;
        }
        self.constant = (
            self.constant.0 * f - other.constant.0 * g,
            self.constant.1 * f - other.constant.1 * g,
        );
        self.normalize();
    }

    /// Drop zero terms and divide everything by the common gcd so the numbers stay small.
    fn normalize(&mut self) {
        self.terms.retain(|_, v| *v != 0);
        let g = self
            .terms
            .values()
            .fold(gcd(self.constant.0, self.constant.1), |acc, v| gcd(acc, *v));
        if g > 1 {
            for v in self.terms.values_mut() {
                *v /= g;
            }
            self.constant = (self.constant.0 / g, self.constant.1 / g);
        }
    }
}

fn gcd(a: isize, b: isize) -> isize {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn solve_for(target: &String, instructions: &Vec<(String, Instruction)>) -> Option<(isize, isize)> {
    let mut pivots: HashMap<String, Equation> = HashMap::new();

    for (name, instruction) in instructions {
        let mut eq = Equation::from_line(name, instruction);
        let known: Vec<String> = eq
            .terms
            .keys()
            .filter(|k| pivots.contains_key(*k))
            .cloned()
            .collect();
        for k in known {
            let Some(&c) = eq.terms.get(&k) else { continue };
            let p = &pivots[&k];
            let pc = p.terms[&k];
            eq.combine(pc, p, c);
        }

        if eq.terms.is_empty() {
            assert_eq!(eq.constant, (0, 0), "contradicting instructions");
            continue;
        }

        let pivot = eq
            .terms
            .keys()
            .find(|k| *k != target)
            .unwrap_or(target)
            .clone();
        let pc = eq.terms[&pivot];
        for other in pivots.values_mut() {
            if let Some(&c) = other.terms.get(&pivot) {
                other.combine(pc, &eq, c);
            }
        }
        pivots.insert(pivot, eq);
    }

    let eq = pivots.get(target)?;
    if eq.terms.len() != 1 {
        return None;
    }
    let k = eq.terms[target];
    let (cx, cy) = eq.constant;
    assert!(
        cx % k == 0 && cy % k == 0,
        "target is not on an integer coordinate"
    );
    Some((-cx / k, -cy / k))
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

fn parse_all_instructions(input: &String) -> Vec<(String, Instruction)> {
    let mut mapping: Vec<(String, Instruction)> = Vec::new();

    let lines: Vec<&str> = input.split("\n").filter(|x| !x.is_empty()).collect();
    for line in lines {
        if line.contains("at") {
            let spl: Vec<&str> = line.split(" ").collect();
            let cords: Vec<isize> = spl[3].split(",").map(|x| x.parse().unwrap()).collect();
            let instr = Instruction::At((cords[0], cords[1]));
            mapping.push((spl[0].parse().unwrap(), instr));
        } else if line.contains("from") {
            let spl: Vec<&str> = line.split(" ").collect();
            let cords: Vec<isize> = spl[2].split(",").map(|x| x.parse().unwrap()).collect();
            let instr = Instruction::From((cords[0], cords[1], spl[4].parse().unwrap()));
            mapping.push((spl[0].parse().unwrap(), instr));
        } else if line.contains("between") {
            let spl: Vec<&str> = line.split(" ").collect();
            let instr = Instruction::Between((spl[3].parse().unwrap(), spl[5].parse().unwrap()));
            mapping.push((spl[0].parse().unwrap(), instr));
        }
    }

    mapping
}
