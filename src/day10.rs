use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn solve(input: String) {
    let regions = parse_input(input);
    task1(regions.iter().cloned().collect());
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
