use itertools::Itertools;

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|line| instructions_for_barcode(line))
        .sum()
}

fn part2(input: &str) -> usize {
    instructions_for_barcode(input.lines().collect::<String>().as_str())
}

fn instructions_for_barcode(input: &str) -> usize {
    let min_instructions = input.chars().filter(|&c| c != '?').unique().count();
    if min_instructions == 0 {
        return 1;
    }

    let mut instruction_size = min_instructions;
    'outer: loop {
        let mut candidate: Vec<char> = input.chars().take(instruction_size).collect();
        for (i, c) in input.chars().enumerate() {
            let cand_slot = i % instruction_size;
            match (candidate[cand_slot], c) {
                (_, '?') => {}
                ('?', c) => candidate[cand_slot] = c,
                (expected, c) => {
                    if expected != c {
                        instruction_size += 1;
                        continue 'outer;
                    }
                }
            }
        }
        return instruction_size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instruction_for_barcode() {
        assert_eq!(instructions_for_barcode("???"), 1);
        assert_eq!(instructions_for_barcode("??b?????"), 1);
        assert_eq!(instructions_for_barcode("??bg?v??"), 4);
        assert_eq!(instructions_for_barcode("o??v???y"), 5);
        assert_eq!(
            instructions_for_barcode(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }
}
