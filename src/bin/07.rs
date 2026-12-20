use std::collections::HashMap;

use advent_of_code::Point;

advent_of_code::solution!(7);

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    At { x: isize, y: isize },
    Offset { x: isize, y: isize, from: String },
    Between { a: String, b: String },
}

type Instructions = HashMap<String, Instruction>;

fn parse_coordinates(pair: &str) -> (isize, isize) {
    let (x, y) = pair.split_once(',').expect("expected x,y");
    (x.parse().expect("invalid x"), y.parse().expect("invalid y"))
}

fn parse_instructions(input: &str) -> Instructions {
    input
        .lines()
        .map(|line| {
            let (key, instruction) = line
                .split_once(" is ")
                .expect("expected name is instruction");
            let instruction = if let Some(pair) = instruction.strip_prefix("at ") {
                let (x, y) = parse_coordinates(pair);
                Instruction::At { x, y }
            } else if let Some(names) = instruction.strip_prefix("between ") {
                let (a, b) = names.split_once(" and ").expect("expected two names");
                Instruction::Between {
                    a: a.into(),
                    b: b.into(),
                }
            } else if let Some((pair, from)) = instruction.split_once(" from ") {
                let (x, y) = parse_coordinates(pair);
                Instruction::Offset {
                    x,
                    y,
                    from: from.into(),
                }
            } else {
                panic!("Unknown instruction {instruction}");
            };
            (key.into(), instruction)
        })
        .collect()
}

impl Instruction {
    fn location(&self, instructions: &Instructions) -> Option<Point> {
        //println!("{:?}", self);
        match self {
            Instruction::At { x, y } => Some(Point { x: *x, y: *y }),
            Instruction::Offset { x, y, from } => {
                let point_from = instructions.get(from)?.location(instructions)?;
                Some(Point {
                    x: point_from.x + x,
                    y: point_from.y + y,
                })
            }
            Instruction::Between { a, b } => {
                let point_a = instructions.get(a)?.location(instructions)?;
                let point_b = instructions.get(b)?.location(instructions)?;
                Some(Point {
                    x: (point_a.x + point_b.x) / 2,
                    y: (point_a.y + point_b.y) / 2,
                })
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let instructions = parse_instructions(input);
    let shovel = instructions["SHOVEL"].location(&instructions)?;
    Some(format!("{},{}", shovel.x, shovel.y))
}

pub fn part_two(input: &str) -> Option<String> {
    let instructions = parse_instructions(input);
    // for i in &instructions {
    //     println!("{:?}", i.1.location(&instructions));
    // }
    let shovel = instructions["X"].location(&instructions)?;
    Some(format!("{},{}", shovel.x, shovel.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
