use std::{result, vec};

advent_of_code::solution!(10);

type Matrix = Vec<Vec<char>>;

pub fn part_one(input: &str) -> Option<u64> {
    let mut result = 1u64;
    let mut matrix: Matrix = vec![];
    for l in input.lines() {
        if l.is_empty() {
           println!("{:?}", matrix);
           result = result * path_each(&matrix).unwrap();
           matrix = vec![];
        } else {
            matrix.push(l.chars().collect());
        }
    }
    None
}

//run bfs from each robot and hope robots don't can't interfere with each other?
fn path_each(matrix: &Matrix) -> Option<u64> {
    let mut result = 0u64;
    for (y, line) in matrix.iter().enumerate() {
        for (x, &c) in line.iter().enumerate() {
            if c == '@' {
                result = result + bfs(matrix, x, y).unwrap();
            }
        }
    }
    None
}

struct Record {
    x: usize, y: usize, steps: usize
}

fn bfs(matrix: &Matrix, x: usize, y: usize) -> Option<u64> {
    let mut queue: Vec<Record> = vec![];
    let weights: Matrix = vec![];
    queue.push(Record { x, y, steps: 0 });
    for (dx, dy) in [(-1, 0),(1,0),(0,-1),(0,1)] {
        let Some(nx) = x.checked_add_signed(dx) else { continue };
        let Some(ny) = y.checked_add_signed(dy) else { continue };
        match matrix[ny][nx] {
            '#' => {},
            '.' => {

            },
            'S' => {

            },
            err=> panic!("Unknown char {err}")
        }
    }
    None
}

fn neighbors(matrix: &Matrix, x: usize, y:usize) -> Vec<Record> {
    for
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
