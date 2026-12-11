use sscanf::sscanf;
use std::collections::HashSet;

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Replace(char, char),
    Oct(),
    Backspace(),
}

impl Button {
    fn from_token(token: &str) -> Self {
        let token = token.trim();
        None.or_else(|| sscanf!(token, "[{usize}]").map(|a| Button::Number(a)))
            .or_else(|| sscanf!(token, "[*{usize}]").map(|a| Button::Multiply(a)))
            .or_else(|| sscanf!(token, "[/{usize}]").map(|a| Button::Divide(a)))
            .or_else(|| sscanf!(token, "[{char}->{char}]").map(|(a, b)| Button::Replace(a, b)))
            .or_else(|| sscanf!(token, "[oct]").map(|()| Button::Oct()))
            .or_else(|| sscanf!(token, "[bksp]").map(|()| Button::Backspace()))
            .unwrap_or_else(|| panic!("failed to parse button '{}'", token))
    }
}

fn press_button(state: usize, button: &Button) -> usize {
    let next_state = match button {
        Button::Number(num) => state * 10 + num,
        Button::Multiply(num) => state * num,
        Button::Divide(num) => state / num,
        Button::Replace(from, to) => state
            .to_string()
            .replace(*from, &to.to_string())
            .parse::<usize>()
            .unwrap(),
        Button::Oct() => format!("{:o}", state).parse::<usize>().unwrap(),
        Button::Backspace() => state / 10,
    };

    if next_state <= 9999 {
        next_state
    } else {
        state
    }
}

fn part1(input: &str) -> usize {
    let buttons: Vec<Button> = input
        .split(' ')
        .map(|token| Button::from_token(token))
        .collect();

    let mut possible_outcomes: HashSet<usize> = HashSet::new();
    possible_outcomes.insert(0);

    let mut stack = vec![(0usize, 0usize)];

    const MAX_DEPTH: usize = 3;

    while let Some((state, depth)) = stack.pop() {
        for button in buttons.iter() {
            let next_state = press_button(state, button);
            possible_outcomes.insert(next_state);

            if depth + 1 < MAX_DEPTH {
                stack.push((next_state, depth + 1));
            }
        }
    }

    possible_outcomes.into_iter().sum()
}

fn part2(input: &str) -> usize {
    let buttons: Vec<Button> = input
        .split(' ')
        .map(|token| Button::from_token(token))
        .collect();

    let mut possible_outcomes: HashSet<usize> = HashSet::new();
    possible_outcomes.insert(0);

    let mut stack = vec![0usize];

    while let Some(state) = stack.pop() {
        for button in buttons.iter() {
            let next_state = press_button(state, button);
            if !possible_outcomes.contains(&next_state) {
                stack.push(next_state);
                possible_outcomes.insert(next_state);
            }
        }
    }

    possible_outcomes.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn sample_test1() {
        assert_eq!(part1(SAMPLE_INPUT), 4268)
    }

    #[test]
    fn sample_part2() {
        assert_eq!(part2(SAMPLE_INPUT), 35332647)
    }
}
