use itertools::Itertools;
use std::{collections::HashMap, iter};

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

const WAYPOINTS: &str = "roygbv";
const N_WAYPOINTS: usize = WAYPOINTS.len();

fn part1(input: &str) -> usize {
    let waypoint_to_index: HashMap<char, usize> =
        WAYPOINTS.char_indices().map(|(i, w)| (w, i)).collect();

    let mut steps = 0;
    let starting_waypoint = WAYPOINTS.chars().next().unwrap();
    let waypoints_iterator = iter::once(starting_waypoint).chain(input.trim().chars());
    for (c, n) in waypoints_iterator.tuple_windows() {
        if c == n {
            steps += N_WAYPOINTS
        }
        let c_i = waypoint_to_index[&c];
        let n_i = waypoint_to_index[&n];
        steps += (N_WAYPOINTS + n_i - c_i) % N_WAYPOINTS;
    }
    steps
}

fn part2(input: &str) -> usize {
    let waypoint_counter = input.trim().chars().counts();
    let waypoint_to_index: HashMap<char, usize> =
        WAYPOINTS.char_indices().map(|(i, w)| (w, i)).collect();
    let waypoint_order: String = WAYPOINTS
        .chars()
        .rev()
        .cycle()
        .skip(N_WAYPOINTS - 1)
        .take(N_WAYPOINTS)
        .collect();

    let mut current = WAYPOINTS.chars().next().unwrap();
    let mut first = true;
    let mut steps = 0;
    for w in waypoint_order
        .chars()
        .filter(|w| waypoint_counter.contains_key(w))
    {
        let c_i = waypoint_to_index[&current];
        let n_i = waypoint_to_index[&w];
        steps += (N_WAYPOINTS + n_i - c_i) % N_WAYPOINTS;

        if first {
            steps += waypoint_counter.get(&w).unwrap() * N_WAYPOINTS;
            first = false;
        } else {
            steps += (waypoint_counter.get(&w).unwrap() - 1) * N_WAYPOINTS;
        }

        current = w;
    }

    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_part1() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn sample_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
