use std::collections::HashSet;

pub fn solve(input: String) {
    let grid: Vec<Vec<bool>> = input
        .split("\n")
        .filter(|x| !x.is_empty())
        .map(|line| {
            line.chars()
                .map(|c| if c == '#' { true } else { false })
                .collect()
        })
        .collect();

    task1(grid.clone());
    task2(grid);
}

type Square = (
    (usize, usize),
    (usize, usize),
    (usize, usize),
    (usize, usize),
);

type Vector = (isize, isize);

fn task1(grid: Vec<Vec<bool>>) {
    let mut counter: usize = 0;
    let mut discovered: HashSet<Square> = HashSet::new();

    for i in 0..grid.len() {
        let line = grid.get(i).unwrap();
        for j in 0..line.len() {
            if *grid.get(i).unwrap().get(j).unwrap() == false {
                continue;
            }
            let adjacent = find_all_adjacent(line, j);
            for adj in adjacent {
                if let Some(square) = find_square(&grid, (i, j), (i, adj)) {
                    if !discovered.contains(&square) {
                        discovered.insert(square);
                        counter += 1;
                    }
                }
            }
        }
    }

    println!("Task 1: {}", counter);
}

fn task2(grid: Vec<Vec<bool>>) {
    let mut counter: usize = 0;
    let mut discovered: HashSet<Square> = HashSet::new();

    for i in 0..grid.len() {
        let line = grid.get(i).unwrap();
        for j in 0..line.len() {
            if *grid.get(i).unwrap().get(j).unwrap() == false {
                continue;
            }
            let adjacent = find_all_adjacent_vectors(&grid, i, j);
            for adj in adjacent {
                if let Some(square) = find_square_vector(&grid, (i, j), adj) {
                    if !discovered.contains(&square) {
                        discovered.insert(square);
                        counter += 1;
                    }
                }
            }
        }
    }

    println!("Task 2: {}", counter);
}

fn find_square(grid: &Vec<Vec<bool>>, tl: (usize, usize), tr: (usize, usize)) -> Option<Square> {
    let distance = tr.1 - tl.1;

    if (tl.0 + distance) >= grid.len() || (tr.0 + distance) >= grid.len() {
        return None;
    }

    if *grid.get(tl.0 + distance).unwrap().get(tl.1).unwrap() == true
        && *grid.get(tr.0 + distance).unwrap().get(tr.1).unwrap() == true
    {
        return Some((tl, tr, (tl.0 + distance, tl.0), (tr.0 + distance, tr.0)));
    }

    None
}

fn find_square_vector(grid: &Vec<Vec<bool>>, point: (usize, usize), v: Vector) -> Option<Square> {
    let tr = add_vectors(point, v);
    if !is_sharp(grid, tr?) {
        return None;
    }

    let v1 = flip_vector_90deg_clockwise(v);
    let br = add_vectors(tr?, v1);
    if !is_sharp(grid, br?) {
        return None;
    }

    let v2 = flip_vector_90deg_clockwise(v1);
    let bl = add_vectors(br?, v2);
    if !is_sharp(grid, bl?) {
        return None;
    }

    Some((point, tr?, br?, bl?))
}

fn is_sharp(grid: &Vec<Vec<bool>>, point: (usize, usize)) -> bool {
    if point.0 >= grid.len() {
        return false;
    }
    let line = grid.get(point.0).unwrap();
    if point.1 >= line.len() {
        return false;
    }

    *line.get(point.1).unwrap() == true
}

fn add_vectors(point: (usize, usize), v: Vector) -> Option<(usize, usize)> {
    let isize_point = (point.0 as isize, point.1 as isize);

    if (isize_point.0 + v.0) < 0 {
        return None;
    }
    if (isize_point.1 + v.1) < 0 {
        return None;
    }
    return Some((
        (isize_point.0 + v.0) as usize,
        (isize_point.1 + v.1) as usize,
    ));
}

fn flip_vector_90deg_clockwise(vec: Vector) -> Vector {
    (vec.1, -1 * vec.0)
}

fn find_all_adjacent(line: &Vec<bool>, j: usize) -> Vec<usize> {
    let mut adj: Vec<usize> = vec![];

    for i in (j + 1)..line.len() {
        if *line.get(i).unwrap() == true {
            adj.push(i);
        }
    }

    adj
}

fn find_all_adjacent_vectors(grid: &Vec<Vec<bool>>, i: usize, j: usize) -> Vec<Vector> {
    let mut adj: Vec<Vector> = vec![];

    for ii in i..grid.len() {
        for jj in (j + 1)..grid.get(ii).unwrap().len() {
            if *grid.get(ii).unwrap().get(jj).unwrap() == true {
                adj.push(((ii - i) as isize, (jj - j) as isize));
            }
        }
    }

    adj
}
