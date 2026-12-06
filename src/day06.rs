use std::collections::{HashMap, HashSet, VecDeque};

pub fn solve(input: String) {
    let mapping: HashMap<usize, HashSet<usize>> = parse_mapping(input);
    task1(&mapping);

    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    task2(&mapping, &anchors, 2026)
}

fn task1(mapping: &HashMap<usize, HashSet<usize>>) {
    let mut dist: HashMap<usize, usize> = HashMap::new();
    let mut queue = VecDeque::new();
    for (&node, neighbours) in mapping {
        if neighbours.len() < 4 {
            dist.insert(node, 0);
            queue.push_back(node);
        }
    }

    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for &next in &mapping[&node] {
            if !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }

    let (&middle, _) = dist.iter().max_by_key(|&(_, &d)| d).unwrap();
    println!("Task 1: {}", middle);
}

pub fn task2(
    mapping: &HashMap<usize, HashSet<usize>>,
    anchors: &[(usize, (isize, isize)); 3],
    target: usize,
) {
    let corners: Vec<usize> = mapping
        .iter()
        .filter(|(_, n)| n.len() == 2)
        .map(|(&k, _)| k)
        .collect();
    let corner_a = corners[0];
    let distances_a = bfs(&mapping, corner_a);
    let corner_b = *corners
        .iter()
        .filter(|&&c| c != corner_a)
        .min_by_key(|c| distances_a[c])
        .unwrap();
    let distances_b = bfs(&mapping, corner_b);
    let side = distances_a[&corner_b];

    let grid = |id: usize| {
        let c = (distances_a[&id] - distances_b[&id] + side) / 2;
        (c, distances_a[&id] - c)
    };

    let (id1, w1) = anchors[0];
    let g1 = grid(id1);

    for k in 0..8 {
        let swap = k & 4 != 0;
        let sx = if k & 2 != 0 { -1 } else { 1 };
        let sy = if k & 1 != 0 { -1 } else { 1 };

        let place = |id: usize| {
            let (gc, gr) = grid(id);
            let (dc, dr) = (gc - g1.0, gr - g1.1);
            let (u, v) = if swap { (dr, dc) } else { (dc, dr) };
            (w1.0 + sx * u, w1.1 + sy * v)
        };

        if anchors.iter().all(|&(id, pos)| place(id) == pos) {
            println!("Task 2: {:?}", place(target));
            return;
        }
    }
}

fn bfs(mapping: &HashMap<usize, HashSet<usize>>, start: usize) -> HashMap<usize, isize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for &next in &mapping[&node] {
            if !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

fn parse_mapping(input: String) -> HashMap<usize, HashSet<usize>> {
    let mut mapping: HashMap<usize, HashSet<usize>> = HashMap::new();

    let manual_instructions: Vec<String> = input
        .split("\n")
        .filter(|x| !x.is_empty())
        .map(|x| x.to_string())
        .collect();

    for instruction in manual_instructions {
        let spl: Vec<&str> = instruction.split("-").collect();
        let from: usize = spl[0].parse().unwrap();
        let to: Vec<usize> = spl[1].split(",").map(|x| x.parse().unwrap()).collect();
        for single_to in to {
            mapping.entry(from).or_default().insert(single_to);
            mapping.entry(single_to).or_default().insert(from);
        }
    }

    mapping
}
