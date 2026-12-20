use super::{parse_instructions, Instruction};
use advent_of_code::Point;
use std::collections::HashMap;

impl Instruction {
    pub(super) fn location(&self, instructions: &HashMap<String, Instruction>) -> Option<Point> {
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
    let instructions: HashMap<_, _> = parse_instructions(input).collect();
    let shovel = instructions["SHOVEL"].location(&instructions)?;
    Some(format!("{},{}", shovel.x, shovel.y))
}
