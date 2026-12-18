use std::collections::HashSet;

use itertools::Itertools;

use crate::CommandType::{Append, Backspace, Divide, Multiply, Octal, ReplaceDigit};

advent_of_code::solution!(5);

#[derive(Debug)]
struct Command {
    operator: CommandType,
    target: Option<usize>,
    source: Option<usize>,
}

#[derive(Debug)]
enum CommandType {
    Append,
    Multiply,
    Divide,
    ReplaceDigit,
    Octal,
    Backspace,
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
            let mut result = 0usize;
            for c in sequence {
                result = execute(result, c);
                if numbers.insert(result) {
                    //println!("{num}: {:?}", &sequence);
                }
            }
        }
    }
    Some(numbers.into_iter().map(|n| n as u64).sum())
}

fn parse_commands(input: &str) -> Vec<Command> {
    let mut commands: Vec<Command> = Vec::new();
    for cmd in input.split_whitespace() {
        let chars: Vec<char> = cmd.chars().collect();
        match chars[1] {
            '/' => commands.push(Command {
                operator: Divide,
                target: Some(parse_digit(chars[2])),
                source: None,
            }),
            '*' => commands.push(Command {
                operator: Multiply,
                target: Some(parse_digit(chars[2])),
                source: None,
            }),
            'o' => commands.push(Command {
                operator: Octal,
                target: None,
                source: None,
            }),
            'b' => commands.push(Command {
                operator: Backspace,
                target: None,
                source: None,
            }),
            _ => {
                if chars[2] == '-' {
                    commands.push(Command {
                        operator: ReplaceDigit,
                        target: Some(parse_digit(chars[4])),
                        source: Some(parse_digit(chars[1])),
                    });
                } else {
                    commands.push(Command {
                        operator: Append,
                        target: Some(parse_digit(chars[1])),
                        source: None,
                    });
                }
            }
        }
    }
    commands
}

fn parse_digit(c: char) -> usize {
    (c as u8 - b'0') as usize
}

fn execute(input: usize, c: &Command) -> usize {
    match c.operator {
        Multiply => input * c.target.unwrap(),
        Divide => input / c.target.unwrap(),
        Append => input * 10 + c.target.unwrap(),
        ReplaceDigit => replace_digit(input, c.source.unwrap(), c.target.unwrap()),
        Octal => format!("{input:o}").parse::<usize>().unwrap(),
        Backspace => (input - input % 10) / 10,
    }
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
            let next = execute(current, cmd);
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
