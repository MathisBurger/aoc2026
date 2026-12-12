use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

/// Again, due to the limitation of time I had some AI help, but
/// the initial idea of how to solve this originated in my mind.
/// Only the implementation code was written by AI
pub fn solve(input: String) {
    let rooms = parse_rooms(input);

    match shortest_path(&rooms, 'T', 8) {
        Some(steps) => println!("Task 1: {}", steps),
        None => println!("Task 1: no path"),
    }
}

const LEFT: u8 = 0;
const RIGHT: u8 = 1;
const TOP: u8 = 2;
const BOTTOM: u8 = 3;

type Port = (u8, u64);

struct Region {
    ports: Vec<Port>,
    dist: Vec<Vec<u64>>,
    index: HashMap<Port, usize>,
}

fn shortest_path(rooms: &HashMap<char, (Room, Room)>, start: char, expansions: u32) -> Option<u64> {
    let mut names: Vec<char> = rooms.keys().copied().collect();
    names.sort();
    let id = |c: &char| {
        names
            .iter()
            .position(|name| name == c)
            .unwrap_or_else(|| panic!("unknown room {c:?}"))
    };
    let symbols: Vec<Vec<Vec<usize>>> = names
        .iter()
        .map(|name| {
            rooms[name]
                .0
                .iter()
                .map(|row| row.iter().map(|c| id(c)).collect())
                .collect()
        })
        .collect();

    let n = rooms[&start].1.len() as u64;
    let s = rooms[&start].0.len() as u64;
    for (name, (grid, walls)) in rooms {
        let square =
            |g: &Room, size| g.len() as u64 == size && g.iter().all(|r| r.len() as u64 == size);
        assert!(square(grid, s), "room {name:?}: symbol grid is not {s}x{s}");
        assert!(square(walls, n), "room {name:?}: wall grid is not {n}x{n}");
    }

    let mut regions: Vec<Region> = names
        .iter()
        .map(|name| leaf_region(&rooms[name].1))
        .collect();
    let mut side = n;
    for _ in 0..=expansions {
        regions = symbols
            .iter()
            .map(|grid| compose(grid, &regions, side))
            .collect();
        side = side.checked_mul(s).expect("maze too large for u64");
    }

    let region = &regions[id(&start)];
    let on = |side: u8| (0..region.ports.len()).filter(move |&i| region.ports[i].0 == side);
    on(LEFT)
        .flat_map(|a| on(RIGHT).map(move |b| region.dist[a][b]))
        .filter(|&d| d != u64::MAX)
        .min()
}

fn leaf_region(walls: &Room) -> Region {
    let n = walls.len();
    let mut openings: Vec<(Port, (usize, usize))> = Vec::new();
    for i in 0..n {
        let pos = i as u64;
        if walls[i][0] == '.' {
            openings.push(((LEFT, pos), (i, 0)));
        }
        if walls[i][n - 1] == '.' {
            openings.push(((RIGHT, pos), (i, n - 1)));
        }
        if walls[0][i] == '.' {
            openings.push(((TOP, pos), (0, i)));
        }
        if walls[n - 1][i] == '.' {
            openings.push(((BOTTOM, pos), (n - 1, i)));
        }
    }

    let dist = openings
        .iter()
        .map(|&(_, (sy, sx))| {
            let mut d = vec![vec![u64::MAX; n]; n];
            d[sy][sx] = 0;
            let mut queue = VecDeque::from([(sy, sx)]);
            while let Some((y, x)) = queue.pop_front() {
                for (ny, nx) in [
                    (y.wrapping_sub(1), x),
                    (y + 1, x),
                    (y, x.wrapping_sub(1)),
                    (y, x + 1),
                ] {
                    if ny < n && nx < n && walls[ny][nx] == '.' && d[ny][nx] == u64::MAX {
                        d[ny][nx] = d[y][x] + 1;
                        queue.push_back((ny, nx));
                    }
                }
            }
            openings.iter().map(|&(_, (ty, tx))| d[ty][tx]).collect()
        })
        .collect();

    live_region(openings.into_iter().map(|(port, _)| port).collect(), dist)
}

fn compose(grid: &[Vec<usize>], parts: &[Region], part_side: u64) -> Region {
    let s = grid.len();
    let mut offset = vec![vec![0; s]; s];
    let mut nodes = 0;
    for r in 0..s {
        for c in 0..s {
            offset[r][c] = nodes;
            nodes += parts[grid[r][c]].ports.len();
        }
    }

    let mut edges: Vec<Vec<(usize, u64)>> = vec![Vec::new(); nodes];
    let mut border: Vec<(Port, usize)> = Vec::new();
    for r in 0..s {
        for c in 0..s {
            let part = &parts[grid[r][c]];
            let base = offset[r][c];
            for (i, &(side, pos)) in part.ports.iter().enumerate() {
                for (j, &d) in part.dist[i].iter().enumerate() {
                    if i != j && d != u64::MAX {
                        edges[base + i].push((base + j, d));
                    }
                }

                let mut link = |nr: usize, nc: usize, facing: u8| {
                    if let Some(&k) = parts[grid[nr][nc]].index.get(&(facing, pos)) {
                        edges[base + i].push((offset[nr][nc] + k, 1));
                    }
                };
                let along = |k: usize| k as u64 * part_side + pos;
                match side {
                    LEFT if c > 0 => link(r, c - 1, RIGHT),
                    LEFT => border.push(((LEFT, along(r)), base + i)),
                    RIGHT if c + 1 < s => link(r, c + 1, LEFT),
                    RIGHT => border.push(((RIGHT, along(r)), base + i)),
                    TOP if r > 0 => link(r - 1, c, BOTTOM),
                    TOP => border.push(((TOP, along(c)), base + i)),
                    _ if r + 1 < s => link(r + 1, c, TOP),
                    _ => border.push(((BOTTOM, along(c)), base + i)),
                }
            }
        }
    }

    let mut border_index = vec![None; nodes];
    for (k, &(_, node)) in border.iter().enumerate() {
        border_index[node] = Some(k);
    }
    let mut dist = vec![vec![u64::MAX; border.len()]; border.len()];
    let mut best = vec![u64::MAX; nodes];
    for (from, &(_, source)) in border.iter().enumerate() {
        best.fill(u64::MAX);
        best[source] = 0;
        let mut queue = BinaryHeap::from([Reverse((0, source))]);
        while let Some(Reverse((d, node))) = queue.pop() {
            if d > best[node] {
                continue;
            }
            if let Some(to) = border_index[node] {
                dist[from][to] = d;
            }
            for &(next, cost) in &edges[node] {
                if d + cost < best[next] {
                    best[next] = d + cost;
                    queue.push(Reverse((d + cost, next)));
                }
            }
        }
    }

    live_region(border.into_iter().map(|(port, _)| port).collect(), dist)
}

/// Keeps only the openings that reach at least one other opening.
fn live_region(ports: Vec<Port>, dist: Vec<Vec<u64>>) -> Region {
    let live: Vec<usize> = (0..ports.len())
        .filter(|&a| (0..ports.len()).any(|b| b != a && dist[a][b] != u64::MAX))
        .collect();
    let ports: Vec<Port> = live.iter().map(|&a| ports[a]).collect();
    let dist = live
        .iter()
        .map(|&a| live.iter().map(|&b| dist[a][b]).collect())
        .collect();
    let index = ports
        .iter()
        .enumerate()
        .map(|(i, &port)| (port, i))
        .collect();
    Region { ports, dist, index }
}

type Room = Vec<Vec<char>>;

fn parse_rooms(input: String) -> HashMap<char, (Room, Room)> {
    let mut rooms = HashMap::new();

    for block in input.split("Room \"").filter(|b| !b.trim().is_empty()) {
        let (name, body) = block.split_once("\":").expect("malformed room header");
        let name = name.chars().next().expect("empty room name");

        let mut grids = body
            .split("\n\n")
            .map(|grid| {
                grid.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(|l| l.chars().collect::<Vec<char>>())
                    .collect::<Room>()
            })
            .filter(|grid| !grid.is_empty());

        let first = grids.next().expect("room is missing its first grid");
        let second = grids.next().expect("room is missing its second grid");
        rooms.insert(name, (first, second));
    }

    rooms
}
