use std::cmp::Reverse;

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> usize {
    let ids = input.lines().map(|id| id.parse::<usize>().unwrap());

    let mut ids_counter = [0u32; 1000];
    for id in ids {
        ids_counter[id] += 1
    }

    let mut indexed: Vec<_> = ids_counter.into_iter().enumerate().collect();
    indexed.sort_unstable_by_key(|&(_i, c)| Reverse(c));

    let res = indexed.iter().take(3).map(|&(i, _c)| i).product();
    res
}

fn part2(input: &str) -> usize {
    let ids = input.lines().map(|id| id.parse::<usize>().unwrap());

    let mut ids_counter = [0u32; 1000];
    ids.for_each(|id| ids_counter[id] += 1);

    let mut indexed: Vec<_> = ids_counter
        .into_iter()
        .enumerate()
        .filter(|&(_i, c)| c != 0)
        .collect();
    indexed.sort_unstable_by_key(|&(_i, c)| c);

    let res = indexed.iter().take(3).map(|&(i, _c)| i).product();
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn sample_part1() {
        assert_eq!(part1(SAMPLE_INPUT), 186276);
    }

    #[test]
    fn sample_part2() {
        assert_eq!(part2(SAMPLE_INPUT), 193050);
    }
}
