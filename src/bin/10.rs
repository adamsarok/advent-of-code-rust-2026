use std::{collections::VecDeque, vec};

advent_of_code::solution!(10);

type Matrix = Vec<Vec<char>>;

pub fn part_one(input: &str) -> Option<u64> {
    let mut result = 1u64;
    let mut matrix: Matrix = Vec::new();
    for l in input.lines() {
        if l.is_empty() {
            result *= path_each(&matrix).unwrap();
            matrix.clear();
        } else {
            matrix.push(l.chars().collect());
        }
    }
    result *= path_each(&matrix).unwrap();
    Some(result)
}

//run bfs from each robot and hope robots don't can't interfere with each other?
fn path_each(matrix: &Matrix) -> Option<u64> {
    let mut result = 0u64;
    for (y, line) in matrix.iter().enumerate() {
        for (x, &c) in line.iter().enumerate() {
            if c == '@' {
                result += bfs(matrix, x, y)?;
            }
        }
    }
    Some(result)
}

struct Record {
    x: usize,
    y: usize,
    steps: usize,
}

fn bfs(matrix: &Matrix, x: usize, y: usize) -> Option<u64> {
    let mut queue = VecDeque::new();
    let mut weights: Vec<Vec<usize>> = matrix
        .iter()
        .map(|row| vec![usize::MAX; row.len()])
        .collect();
    queue.push_back(Record { x, y, steps: 1 });
    weights[y][x] = 0;
    while let Some(next) = queue.pop_front() {
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let Some(nx) = next.x.checked_add_signed(dx) else {
                continue;
            };
            let Some(ny) = next.y.checked_add_signed(dy) else {
                continue;
            };
            match matrix[ny][nx] {
                '#' | '@' => {}
                '.' => {
                    if next.steps < weights[ny][nx] {
                        weights[ny][nx] = next.steps;
                        queue.push_back(Record {
                            x: nx,
                            y: ny,
                            steps: next.steps + 1,
                        });
                    }
                }
                'S' => return Some(next.steps as u64),
                err => panic!("Unknown char {err}"),
            }
        }
    }
    None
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
