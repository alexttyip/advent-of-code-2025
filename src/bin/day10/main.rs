#![feature(test)]

use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::time::Instant;

fn parse_line(line: &str) -> (usize, Vec<Vec<usize>>, Vec<usize>) {
    let mut words = line.split_whitespace();

    let mut diagram = words.next().unwrap();
    diagram = &diagram[1..diagram.len() - 1];

    let target_diagram = diagram
        .chars()
        .rev()
        .fold(0, |acc, curr| acc * 2 + (curr == '#') as usize);

    let raw_joltage = words.next_back().unwrap();
    let joltage = raw_joltage[1..raw_joltage.len() - 1]
        .split(',')
        .flat_map(|raw_int| raw_int.parse::<usize>())
        .collect_vec();

    let buttons = words
        .map(|raw_button| {
            raw_button[1..raw_button.len() - 1]
                .split(',')
                .flat_map(|raw_int| raw_int.parse::<usize>())
                .collect_vec()
        })
        .collect_vec();

    (target_diagram, buttons, joltage)
}

fn dfs(
    target: usize,
    mut state: usize,
    buttons: &Vec<usize>,
    i: usize,
    cache: &mut HashMap<(usize, usize), isize>,
) -> isize {
    if target == state {
        return 0;
    }

    if i == buttons.len() {
        return -1;
    }

    let key = (state, i);

    if let Some(out) = cache.get(&(key)) {
        return *out;
    }

    let mut ans = 9999999;
    for button in buttons {
        state ^= button;

        let out = 1isize + dfs(target, state, buttons, i + 1, cache);
        if out > 0 {
            ans = ans.min(out);
        }

        state ^= button;
    }

    cache.insert(key, ans);

    ans
}

fn part1() -> usize {
    let lines = include_str!("input.txt").lines().map(parse_line);

    lines
        .map(|(target_diagram, buttons, _)| {
            let buttons = buttons
                .iter()
                .map(|button| button.iter().map(|i| 2u32.pow(*i as u32) as usize).sum())
                .collect_vec();

            dfs(target_diagram, 0, &buttons, 0, &mut HashMap::new())
        })
        .sum::<isize>()
        .unsigned_abs()
}

fn solve_joltage(mut joltage: Vec<usize>, buttons: Vec<usize>) -> isize {
    if joltage.iter().all(|level| *level == 0) {
        return 0;
    }

    let target_parity = joltage
        .iter()
        .fold(0, |acc, curr| acc * 2 + (curr % 2 == 1) as usize);

    println!("{:#06b}", target_parity);

    let ans = dfs(target_parity, 0, &buttons, 0, &mut HashMap::new());

    joltage.iter_mut().for_each(|level| {
        if *level % 2 != 0 {
            *level -= 1;
        }

        *level /= 2;
    });

    dbg!(ans);

    ans + solve_joltage(joltage, buttons) * 2 
}

fn part2() -> isize {
    let lines = include_str!("ex.txt").lines().map(parse_line);

    let mut ans = 0;

    for (_, buttons, joltage) in lines {
        let buttons = buttons
            .iter()
            .map(|button| button.iter().map(|i| 2u32.pow(*i as u32) as usize).sum())
            .collect_vec();

        let a = solve_joltage(joltage, buttons);

        dbg!(a);

        ans += a;

        // let mut counts = vec![0; joltage.len()];

        // dbg!(buttons.iter().flatten().counts());

        // dbg!(ans);
        // let mut queue = BinaryHeap::from_iter((0..buttons.len()).map(|i| {
        //     let mut v = vec![0; buttons.len()];
        //     v[i] = 1;
        //     (Reverse(1), v)
        // }));
        // let mut seen = HashSet::new();
        //
        // ans += solve_joltage(&buttons, &joltage, &mut queue, &mut seen);

        /*        dbg!(ans);
                for i in 1.. {
                    'comb: for combination in buttons.iter().combinations_with_replacement(i) {
                        let mut state = vec![0; joltage.len()];

                        for &i in combination.iter().flat_map(|comb| *comb) {
                            let d = state.get_mut(i as usize).unwrap();
                            *d += 1;

                            if *d > joltage[i as usize] {
                                continue 'comb;
                            }
                        }

                        if state == joltage {
                            ans += i;
                            continue 'line;
                        }
                    }
                }
        */
    }

    ans
}

pub fn main() {
    let mut now = Instant::now();
    let part1 = part1();
    let part1_elapsed = now.elapsed();

    now = Instant::now();
    let part2 = part2();
    let part2_elapsed = now.elapsed();

    println!("--- Day 10 ---");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    println!("Part 1 took: {:.2?}", part1_elapsed);
    println!("Part 2 took: {:.2?}", part2_elapsed);

    assert_eq!(part1, 411);
    assert_eq!(part2, 16063);
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;

    #[bench]
    fn bench_part1(b: &mut Bencher) {
        b.iter(part1);
    }

    #[bench]
    fn bench_part2(b: &mut Bencher) {
        b.iter(part2);
    }
}
