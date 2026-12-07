use itertools::iproduct;

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> usize {
    let map = parse_input(input);
    let height = map.len();
    let width = map[0].len();

    let mut counter = 0;
    for i in 0..height {
        for j in 0..width {
            if !map[i][j] {
                continue;
            }
            let mut d = 1;
            while i + d < height && j + d < width {
                if map[i + d][j + d] && map[i][j + d] && map[i + d][j] {
                    counter += 1;
                }
                d += 1;
            }
        }
    }

    counter
}

fn part2(input: &str) -> usize {
    let map = parse_input(input);
    let height = map.len();
    let width = map[0].len();
    const EPSILON: f32 = 0.001;

    let mut counter = 0;
    for (i1, j1) in iproduct!(0..height, 0..width) {
        if !map[i1][j1] {
            continue;
        }
        for (i2, j2) in iproduct!(i1..height, j1 + 1..width) {
            if i1 == i2 && j1 == j2 {
                continue;
            }
            if !map[i2][j2] {
                continue;
            }
            let center = ((i1 + i2) as f32 / 2.0, (j1 + j2) as f32 / 2.0);
            let diff = (i2 as f32 - center.0, j2 as f32 - center.1);
            let rot = rotate_cw(diff);
            let corner1 = (center.0 + rot.0, center.1 + rot.1);
            let corner2 = (center.0 - rot.0, center.1 - rot.1);

            let Some(corner1) = try_to_int(corner1.0, EPSILON).zip(try_to_int(corner1.1, EPSILON))
            else {
                continue;
            };
            let Some(corner2) = try_to_int(corner2.0, EPSILON).zip(try_to_int(corner2.1, EPSILON))
            else {
                continue;
            };

            if !(0..height).contains(&(corner1.0 as usize))
                || !(0..height).contains(&(corner2.0 as usize))
            {
                continue;
            }
            if !(0..width).contains(&(corner1.1 as usize))
                || !(0..width).contains(&(corner2.1 as usize))
            {
                continue;
            }

            if map[corner1.0 as usize][corner1.1 as usize]
                && map[corner2.0 as usize][corner2.1 as usize]
            {
                counter += 1;
                //dbg!(counter, (i1, j1), (i2, j2), corner1, corner2, "====");
            }
        }
    }

    counter
}

fn parse_input(input: &str) -> Vec<Vec<bool>> {
    let mut map: Vec<Vec<bool>> = vec![];
    for line in input.lines() {
        let row: Vec<bool> = line.chars().map(|c| c == '#').collect();
        map.push(row);
    }
    map
}

fn try_to_int(val: f32, epsilon: f32) -> Option<i32> {
    let rounded = val.round();
    if (rounded - val).abs() <= epsilon {
        Some(rounded as i32)
    } else {
        None
    }
}

fn rotate_cw((x, y): (f32, f32)) -> (f32, f32) {
    (y, -x)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT1: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const SAMPLE_INPUT2: &str = "#..#
.##.
.##.
#..#";

    const SAMPLE_INPUT3: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const SAMPLE_INPUT4: &str = "#####
#####
#####
#####
#####";

    #[test]
    fn sample_part1() {
        assert_eq!(part1(SAMPLE_INPUT1), 1);
        assert_eq!(part1(SAMPLE_INPUT2), 2);
        assert_eq!(part1(SAMPLE_INPUT3), 5);
        assert_eq!(part1(SAMPLE_INPUT4), 30);
    }

    #[test]
    fn sample_part2() {
        //assert_eq!(part2(SAMPLE_INPUT1), 5);
        assert_eq!(part2(SAMPLE_INPUT3), 6);
    }
}
