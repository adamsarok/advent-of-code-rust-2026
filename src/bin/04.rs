use itertools::Itertools;

advent_of_code::solution!(4);

//roygbv?
pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0u64;
    for s in input.lines() {
        if let Some(result) = solve(s) {
            total += result as u64;
        }
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let joined: String = input.lines().collect();
    Some(solve(&joined).unwrap() as u64)
}

//naive solution is a bit... slow for part2 :-D
//need to check if for a given pattern size, characters at the same index match or ?
//size 3 valid combination:
//r g b
//r ? b
//? g b
//r
fn solve(input: &str) -> Option<usize> {
    for size in 1..=input.len() {
        let mut pattern = vec![b'?'; size];
        let valid = input.bytes().enumerate().all(|(index, c)| {
            if c == b'?' {
                return true;
            }

            let slot = &mut pattern[index % size];

            if *slot == b'?' {
                *slot = c;
            }

            *slot == c
        });

        if valid {
            return Some(size);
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
        assert_eq!(result, Some(29));
    }
}
