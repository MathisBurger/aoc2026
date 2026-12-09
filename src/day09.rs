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
    task2(&grid);
}

fn task1(grid: &Vec<Vec<char>>) {
    let deduced = deduce(grid);
    println!("Task 1: {}", print_time(&deduced));
}

/// tbh, task2 today is written by AI. The ideas are mine, but the actual implementation
/// today is AI-written. I had tremendous lack of time but still wanted to resolve this.
/// I feel a bit ashamed tbh
fn task2(grid: &Vec<Vec<char>>) {
    let board = Board::new(grid).expect("board is contradictory");
    let solved = search(board).expect("no single loop possible");
    println!("Task 2: {}", print_time(&solved.to_grid()));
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

// ---------------------------------------------------------------------------

type Pos = (usize, usize);

fn search(mut board: Board) -> Option<Board> {
    if !board.propagate() {
        return None;
    }
    let Some((pos, side)) = board.pick_edge() else {
        return Some(board);
    };
    for value in [true, false] {
        let mut branch = board.clone();
        if branch.set_side(pos, side, value) {
            if let Some(solved) = search(branch) {
                return Some(solved);
            }
        }
    }
    None
}

#[derive(Clone)]
struct Board<'a> {
    grid: &'a Vec<Vec<char>>,
    edges: Vec<Vec<Sides>>,
    end: Vec<Vec<Pos>>,
    length: Vec<Vec<usize>>,
    traces: usize,
    queue: Vec<Pos>,
}

impl<'a> Board<'a> {
    fn new(grid: &'a Vec<Vec<char>>) -> Option<Board<'a>> {
        let mut board = Board {
            grid,
            edges: grid.iter().map(|row| vec![[None; 4]; row.len()]).collect(),
            end: grid
                .iter()
                .enumerate()
                .map(|(r, row)| (0..row.len()).map(|c| (r, c)).collect())
                .collect(),
            length: grid.iter().map(|row| vec![1; row.len()]).collect(),
            traces: grid.iter().flatten().filter(|t| **t != '#').count(),
            queue: Vec::new(),
        };

        for r in 0..grid.len() {
            for c in 0..grid[r].len() {
                let tile = grid[r][c];
                for side in Side::ALL {
                    let value = if tile == '#' {
                        Some(false)
                    } else if let Some(sides) = shape_sides(tile) {
                        Some(sides.contains(&side))
                    } else if neighbour(grid, (r, c), side).is_none() {
                        Some(false)
                    } else {
                        None
                    };
                    if let Some(value) = value {
                        if !board.set_side((r, c), side, value) {
                            return None;
                        }
                    }
                }
            }
        }
        Some(board)
    }

    fn count(&self, pos: Pos, value: bool) -> usize {
        self.edges[pos.0][pos.1]
            .iter()
            .filter(|s| **s == Some(value))
            .count()
    }

    fn set_side(&mut self, pos: Pos, side: Side, value: bool) -> bool {
        if let Some(existing) = self.edges[pos.0][pos.1][side.index()] {
            return existing == value;
        }
        let next = neighbour(self.grid, pos, side);
        if value {
            match next {
                None => return false,
                Some(n) if self.count(pos, true) >= 2 || self.count(n, true) >= 2 => return false,
                _ => {}
            }
        }

        self.edges[pos.0][pos.1][side.index()] = Some(value);
        self.queue.push(pos);
        if let Some(n) = next {
            let opposite = side.opposite().index();
            match self.edges[n.0][n.1][opposite] {
                Some(existing) if existing != value => return false,
                Some(_) => {}
                None => {
                    self.edges[n.0][n.1][opposite] = Some(value);
                    self.queue.push(n);
                }
            }
            if value {
                return self.join(pos, n);
            }
        }
        true
    }

    /// Merges the chains of two cells that just got connected.
    fn join(&mut self, a: Pos, b: Pos) -> bool {
        let end_a = self.end[a.0][a.1];
        let end_b = self.end[b.0][b.1];
        if end_a == b {
            // This edge closes a loop: only fine if the loop covers every trace
            return self.length[a.0][a.1] == self.traces;
        }

        let length = self.length[a.0][a.1] + self.length[b.0][b.1];
        self.end[end_a.0][end_a.1] = end_b;
        self.end[end_b.0][end_b.1] = end_a;
        self.length[end_a.0][end_a.1] = length;
        self.length[end_b.0][end_b.1] = length;

        // If both new ends are next to each other, connecting them would close the loop too early
        if length < self.traces {
            for side in Side::ALL {
                // A chain of two cells has its ends already joined by the edge just set
                if neighbour(self.grid, end_a, side) == Some(end_b)
                    && self.edges[end_a.0][end_a.1][side.index()] != Some(true)
                {
                    return self.set_side(end_a, side, false);
                }
            }
        }
        true
    }

    /// Applies "exactly two connections per trace" until nothing changes.
    fn propagate(&mut self) -> bool {
        while let Some(pos) = self.queue.pop() {
            if self.grid[pos.0][pos.1] == '#' {
                continue;
            }
            let on = self.count(pos, true);
            let off = self.count(pos, false);
            if on > 2 || off > 2 {
                return false;
            }

            let fill = if on == 2 {
                false
            } else if off == 2 {
                true
            } else {
                continue;
            };
            for side in Side::ALL {
                if self.edges[pos.0][pos.1][side.index()].is_none()
                    && !self.set_side(pos, side, fill)
                {
                    return false;
                }
            }
        }
        true
    }

    fn pick_edge(&self) -> Option<(Pos, Side)> {
        let mut fallback = None;
        for r in 0..self.grid.len() {
            for c in 0..self.grid[r].len() {
                let Some(side) = Side::ALL
                    .into_iter()
                    .find(|s| self.edges[r][c][s.index()].is_none())
                else {
                    continue;
                };
                if self.count((r, c), true) == 1 {
                    return Some(((r, c), side));
                }
                fallback.get_or_insert(((r, c), side));
            }
        }
        fallback
    }

    fn to_grid(&self) -> Vec<Vec<char>> {
        let mut result = self.grid.clone();
        for r in 0..self.grid.len() {
            for c in 0..self.grid[r].len() {
                if self.grid[r][c] != '.' {
                    continue;
                }
                if let Some((shape, _, _)) = SHAPES.iter().find(|(_, sides, _)| {
                    Side::ALL
                        .iter()
                        .all(|s| self.edges[r][c][s.index()] == Some(sides.contains(s)))
                }) {
                    result[r][c] = *shape;
                }
            }
        }
        result
    }
}
