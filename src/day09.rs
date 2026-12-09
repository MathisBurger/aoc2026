#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Up,
    Right,
    Down,
    Left,
}

impl Side {
    const ALL: [Side; 4] = [Side::Up, Side::Right, Side::Down, Side::Left];

    fn index(self) -> usize {
        self as usize
    }

    fn opposite(self) -> Side {
        match self {
            Side::Up => Side::Down,
            Side::Right => Side::Left,
            Side::Down => Side::Up,
            Side::Left => Side::Right,
        }
    }

    fn delta(self) -> (isize, isize) {
        match self {
            Side::Up => (-1, 0),
            Side::Right => (0, 1),
            Side::Down => (1, 0),
            Side::Left => (0, -1),
        }
    }
}

type Sides = [Option<bool>; 4];

const SHAPES: [(char, [Side; 2], u64); 6] = [
    ('|', [Side::Up, Side::Down], 2),
    ('-', [Side::Left, Side::Right], 3),
    ('F', [Side::Down, Side::Right], 5),
    ('7', [Side::Down, Side::Left], 7),
    ('L', [Side::Up, Side::Right], 11),
    ('J', [Side::Up, Side::Left], 13),
];

pub fn solve(input: String) {
    let grid: Vec<Vec<char>> = input
        .split("\n")
        .filter(|x| !x.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    task1(&grid);
}

fn task1(grid: &Vec<Vec<char>>) {
    let deduced = deduce(grid);
    println!("Task 1: {}", print_time(&deduced));
}

fn shape_sides(c: char) -> Option<[Side; 2]> {
    SHAPES
        .iter()
        .find(|(s, _, _)| *s == c)
        .map(|(_, sides, _)| *sides)
}

fn neighbour(grid: &Vec<Vec<char>>, pos: (usize, usize), side: Side) -> Option<(usize, usize)> {
    let (dr, dc) = side.delta();
    let r = pos.0.checked_add_signed(dr)?;
    let c = pos.1.checked_add_signed(dc)?;
    if r < grid.len() && c < grid[r].len() {
        Some((r, c))
    } else {
        None
    }
}

fn set_side(
    grid: &Vec<Vec<char>>,
    edges: &mut Vec<Vec<Sides>>,
    queue: &mut Vec<(usize, usize)>,
    pos: (usize, usize),
    side: Side,
    value: bool,
) {
    let mut targets = vec![(pos, side)];
    if let Some(n) = neighbour(grid, pos, side) {
        targets.push((n, side.opposite()));
    }
    for ((r, c), s) in targets {
        match edges[r][c][s.index()] {
            Some(existing) => assert_eq!(existing, value, "contradiction at ({}, {})", r, c),
            None => {
                edges[r][c][s.index()] = Some(value);
                queue.push((r, c));
            }
        }
    }
}

fn deduce(grid: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut edges: Vec<Vec<Sides>> = grid.iter().map(|row| vec![[None; 4]; row.len()]).collect();
    let mut queue: Vec<(usize, usize)> = Vec::new();

    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            let tile = grid[r][c];
            for side in Side::ALL {
                if tile == '#' {
                    edges[r][c][side.index()] = Some(false);
                } else if let Some(sides) = shape_sides(tile) {
                    set_side(
                        grid,
                        &mut edges,
                        &mut queue,
                        (r, c),
                        side,
                        sides.contains(&side),
                    );
                } else {
                    let blocked = match neighbour(grid, (r, c), side) {
                        None => true,
                        Some((nr, nc)) => grid[nr][nc] == '#',
                    };
                    if blocked {
                        set_side(grid, &mut edges, &mut queue, (r, c), side, false);
                    }
                }
            }
        }
    }

    while let Some((r, c)) = queue.pop() {
        if grid[r][c] != '.' {
            continue;
        }
        let sides = edges[r][c];
        let on = sides.iter().filter(|s| **s == Some(true)).count();
        let off = sides.iter().filter(|s| **s == Some(false)).count();

        let fill = if on == 2 {
            false
        } else if off == 2 {
            true
        } else {
            continue;
        };
        for side in Side::ALL {
            if sides[side.index()].is_none() {
                set_side(grid, &mut edges, &mut queue, (r, c), side, fill);
            }
        }
    }

    let mut result = grid.clone();
    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            if grid[r][c] != '.' {
                continue;
            }
            if let Some((shape, _, _)) = SHAPES.iter().find(|(_, sides, _)| {
                Side::ALL
                    .iter()
                    .all(|s| edges[r][c][s.index()] == Some(sides.contains(s)))
            }) {
                result[r][c] = *shape;
            }
        }
    }
    result
}

fn print_time(grid: &Vec<Vec<char>>) -> u64 {
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, tile) in row.iter().enumerate() {
            if let Some((_, _, cost)) = SHAPES.iter().find(|(s, _, _)| s == tile) {
                total += cost * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}
