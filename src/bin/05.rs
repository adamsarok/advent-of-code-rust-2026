use std::collections::HashSet;

use itertools::Itertools;

use crate::Command::{Append, Backspace, Divide, Multiply, Octal, ReplaceDigit};

advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy)]
enum Command {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    ReplaceDigit { source: usize, target: usize },
    Octal,
    Backspace,
}

impl Command {
    fn execute(self, input: usize) -> usize {
        match self {
            Self::Multiply(n) => input * n,
            Self::Divide(n) => input / n,
            Self::Append(n) => input * 10 + n,
            Self::ReplaceDigit { source, target } => replace_digit(input, source, target),
            Self::Octal => format!("{input:o}").parse().unwrap(),
            Self::Backspace => input / 10,
        }
    }
}

//all numbers with at most 3 button presses
pub fn part_one(input: &str) -> Option<u64> {
    let mut numbers: HashSet<usize> = HashSet::new();
    let commands = parse_commands(input);
    for length in 1..=3 {
        for sequence in (0..length)
            .map(|_| commands.iter())
            .multi_cartesian_product()
        {
            let result = sequence
                .into_iter()
                .fold(0, |acc, cmd| cmd.execute(acc));

            numbers.insert(result);
        }
    }
    Some(numbers.into_iter().map(|n| n as u64).sum())
}

fn parse_commands(input: &str) -> Vec<Command> {
    let mut commands: Vec<Command> = Vec::new();
    for cmd in input.split_whitespace() {
        let chars: Vec<char> = cmd.chars().collect();
        let command = match chars[1] {
            '/' => Divide(parse_digit(chars[2])),
            '*' => Multiply(parse_digit(chars[2])),
            'o' => Octal,
            'b' => Backspace,
            _ if chars[2] == '-' => ReplaceDigit {
                source: parse_digit(chars[1]),
                target: parse_digit(chars[4]),
            },
            _ => Append(parse_digit(chars[1])),
        };
        commands.push(command);
    }
    commands
}

fn parse_digit(c: char) -> usize {
    (c as u8 - b'0') as usize
}

fn replace_digit(mut n: usize, source: usize, target: usize) -> usize {
    if n == 0 {
        return if source == 0 { target } else { 0 };
    }

    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        let digit = n % 10;
        let digit = if digit == source { target } else { digit };

        result += digit * place;
        n /= 10;
        if n > 0 {
            place *= 10;
        }
    }

    result
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut visited = HashSet::from([0usize]);
    let commands = parse_commands(input);
    let mut stack = vec![0usize]; //don't need to store what commands were used to reach a value, only that we reached number X
    while let Some(current) = stack.pop() {
        for cmd in &commands {
            let next = cmd.execute(current);
            if next > 9999 {
                continue;
            }
            if visited.insert(next) {
                stack.push(next);
            }
        }
    }
    Some(visited.into_iter().map(|n| n as u64).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
