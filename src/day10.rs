use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

pub fn solve(input: String) {
    let regions = parse_input(input);
    task1(regions.iter().cloned().collect());
    task2(regions);
}

fn task2(regions: Vec<Region>) {
    let mut total = 1;
    for region in regions {
        total *= solve_region2(&region);
    }

    println!("Task 2: {}", total);
}

fn solve_region2(region: &Region) -> usize {
    let shelter = find_shelters(&region);
    let mut robots = find_robots(&region);
    robots.sort();

    // Lower bound for the remaining steps: the robot furthest away from a shelter.
    let mut distance = HashMap::new();
    let estimate = |state: &Vec<(isize, isize)>, distance: &mut HashMap<(isize, isize), usize>| {
        state
            .iter()
            .map(|&robot| {
                *distance
                    .entry(robot)
                    .or_insert_with(|| shortest_path_to_shelter(region, robot).unwrap().0)
            })
            .max()
            .unwrap_or(0)
    };

    let mut queue = BinaryHeap::new();
    queue.push(Reverse((estimate(&robots, &mut distance), 0, robots)));
    let mut seen = HashSet::new();

    while let Some(Reverse((_, steps, state))) = queue.pop() {
        if !seen.insert(state.clone()) {
            continue;
        }
        if is_every_robot_on_shelter(&state, &shelter) {
            return steps;
        }
        for signal in Signal::ALL {
            let next_state = apply_signal(region, &state, signal);
            if !seen.contains(&next_state) {
                let priority = steps + 1 + estimate(&next_state, &mut distance);
                queue.push(Reverse((priority, steps + 1, next_state)));
            }
        }
    }

    unreachable!("This piece of code is unrechable")
}

enum Signal {
    Up,
    Down,
    Left,
    Right,
}

impl Signal {
    const ALL: [Signal; 4] = [Signal::Down, Signal::Up, Signal::Left, Signal::Right];
}

fn apply_signal(
    region: &Region,
    robots: &Vec<(isize, isize)>,
    signal: Signal,
) -> Vec<(isize, isize)> {
    let (dx, dy) = match signal {
        Signal::Up => (-1, 0),
        Signal::Down => (1, 0),
        Signal::Left => (0, -1),
        Signal::Right => (0, 1),
    };

    let mut order = robots.clone();
    order.sort_by_key(|&(x, y)| Reverse(x * dx + y * dy)); // First robot shall go first

    let mut occupied: HashSet<(isize, isize)> = robots.iter().copied().collect();
    let mut result = Vec::with_capacity(robots.len());

    for pos in order {
        let cand = (pos.0 + dx, pos.1 + dy);
        if passable(region, cand) && !occupied.contains(&cand) {
            occupied.remove(&pos);
            occupied.insert(cand);
            result.push(cand);
        } else {
            result.push(pos);
        }
    }

    result.sort();
    result
}

fn passable(region: &Region, (x, y): (isize, isize)) -> bool {
    if x < 0 || y < 0 {
        return false;
    }
    match region.get(y as usize).and_then(|row| row.get(x as usize)) {
        None | Some(TileType::Crystal) => false,
        Some(_) => true,
    }
}

fn is_every_robot_on_shelter(
    state: &Vec<(isize, isize)>,
    shelter: &HashSet<(isize, isize)>,
) -> bool {
    let mut set = HashSet::new();
    for loc in state {
        if shelter.contains(loc) && !set.contains(loc) {
            set.insert(loc);
        }
    }

    set.len() == shelter.len()
}

fn task1(regions: Vec<Region>) {
    let mut total = 1;
    for region in regions {
        total *= solve_region(region);
    }

    println!("Task 1: {}", total);
}

fn solve_region(mut region: Region) -> usize {
    let robots = find_robots(&region);
    occupy_shelters(&mut region, robots).iter().sum()
}

fn occupy_shelters(region: &mut Region, mut robots: Vec<(isize, isize)>) -> Vec<usize> {
    let mut taken = Vec::new();

    while !robots.is_empty() {
        let closest = robots
            .iter()
            .enumerate()
            .filter_map(|(i, &robot)| {
                shortest_path_to_shelter(region, robot).map(|(dist, shelter)| (dist, i, shelter))
            })
            .min_by_key(|&(dist, _, _)| dist);

        let Some((dist, robot_index, (sx, sy))) = closest else {
            break;
        };

        region[sy as usize][sx as usize] = TileType::Crystal;
        robots.swap_remove(robot_index);
        taken.push(dist);
    }

    taken
}

fn shortest_path_to_shelter(
    region: &Region,
    start: (isize, isize),
) -> Option<(usize, (isize, isize))> {
    let height = region.len();
    let width = region.iter().map(|row| row.len()).max().unwrap_or(0);
    let mut dist = vec![vec![usize::MAX; width]; height];
    let mut heap = BinaryHeap::new();

    dist[start.1 as usize][start.0 as usize] = 0;
    heap.push(Reverse((0usize, start)));

    while let Some(Reverse((cost, (x, y)))) = heap.pop() {
        if region[y as usize][x as usize] == TileType::Shelter {
            return Some((cost, (x, y)));
        }
        if cost > dist[y as usize][x as usize] {
            continue;
        }
        for (dx, dy) in [(0isize, -1isize), (1, 0), (0, 1), (-1, 0)] {
            let (nx, ny) = (x + dx, y + dy);
            if ny < 0 || nx < 0 {
                continue;
            }
            let Some(tile) = region.get(ny as usize).and_then(|row| row.get(nx as usize)) else {
                continue;
            };
            if *tile == TileType::Crystal {
                continue;
            }
            let next = cost + 1;
            if next < dist[ny as usize][nx as usize] {
                dist[ny as usize][nx as usize] = next;
                heap.push(Reverse((next, (nx, ny))));
            }
        }
    }

    None
}

fn find_robots(region: &Region) -> Vec<(isize, isize)> {
    region
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, tile)| **tile == TileType::Robot)
                .map(move |(x, _)| (x as isize, y as isize))
        })
        .collect()
}

fn find_shelters(region: &Region) -> HashSet<(isize, isize)> {
    region
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, tile)| **tile == TileType::Shelter)
                .map(move |(x, _)| (x as isize, y as isize))
        })
        .collect()
}

#[derive(PartialEq, Eq, Clone)]
enum TileType {
    Robot,
    Crystal,
    Path,
    Shelter,
}

type Region = Vec<Vec<TileType>>;

fn parse_input(input: String) -> Vec<Region> {
    let region_texts: Vec<&str> = input.split("\n\n").collect();

    region_texts
        .iter()
        .map(|region| {
            region
                .split("\n")
                .map(|row| row.chars().map(map_char).collect())
                .collect()
        })
        .collect()
}

fn map_char(c: char) -> TileType {
    match c {
        '@' => TileType::Robot,
        '#' => TileType::Crystal,
        '.' => TileType::Path,
        'S' => TileType::Shelter,
        _ => panic!("This is not allowed"),
    }
}
