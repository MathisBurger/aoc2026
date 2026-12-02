use std::{cmp::Reverse, collections::HashMap, sync::LazyLock};

pub fn solve(input: String) {
    let mut distance_cache: HashMap<(char, char), usize> = HashMap::new();
    let mut chars: Vec<char> = input.chars().filter(|x| *x != '\n').collect();

    let task1 = calc_total_distance(&chars, &mut distance_cache);
    println!("Task 1: {}", task1);
    chars.sort_unstable_by_key(|&c| Reverse(distance('r', c, &mut distance_cache)));
    let task2 = calc_total_distance(&chars, &mut distance_cache);
    println!("Task 2: {}", task2);
}

fn calc_total_distance(chars: &Vec<char>, cache: &mut HashMap<(char, char), usize>) -> usize {
    let mut current = 'r';

    let mut res_distance: usize = 0;

    for i in 0..chars.len() {
        res_distance += distance(current, *chars.get(i).unwrap(), cache);
        current = *chars.get(i).unwrap();
    }

    return res_distance;
}

const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

static INDEX: LazyLock<HashMap<char, usize>> =
    LazyLock::new(|| ORDER.iter().enumerate().map(|(i, &c)| (c, i + 1)).collect());

fn distance(from: char, to: char, cache: &mut HashMap<(char, char), usize>) -> usize {
    let cache_key = (from, to);
    if cache.contains_key(&cache_key) {
        return *cache.get(&cache_key).unwrap();
    }

    if from == to {
        return 6;
    }

    let from_pos = INDEX[&from];
    let to_pos = INDEX[&to];

    if to_pos < from_pos {
        let res = (INDEX[&'v'] - from_pos) + (to_pos - INDEX[&'r']) + 1;
        cache.insert(cache_key, res);
        return res;
    }

    let res = to_pos - from_pos;
    cache.insert(cache_key, res);
    return res;
}
