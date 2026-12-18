use itertools::Itertools;

advent_of_code::solution!(4);

//roygbv?
pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0u64;
    for s in input.lines() {
        if let Some(result) = solve(s) {
            total += result.len() as u64;
        }
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let joined: String = input.lines().collect();
    Some(solve(&joined).unwrap().len() as u64)
}

fn solve(input: &str) -> Option<String> {
    for size in 1..=input.len() {
        for s in combinations(size) {
            if s.chars().cycle().take(input.len()).zip(input.chars()).all(|(c, target)| target == c || target == '?' ) {
                return Some(s);
            }
        }
    }
    None
}

fn combinations(x: usize) -> impl Iterator<Item = String> {
    (0..x)
        .map(|_| "roygbv".chars())
        .multi_cartesian_product()
        .map(|chars| chars.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
