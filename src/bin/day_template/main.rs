fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> usize {
    0
}
fn part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "";

    #[test]
    fn sample_part1() {
        assert_eq!(part1(SAMPLE_INPUT), 0);
    }

    #[test]
    fn sample_part2() {
        assert_eq!(part2(SAMPLE_INPUT), 0);
    }
}
