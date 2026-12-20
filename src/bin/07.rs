advent_of_code::solution!(7);

#[path = "07/part_one.rs"]
mod part_one;
#[path = "07/part_two.rs"]
mod part_two;

pub use part_one::part_one;
pub use part_two::part_two;

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    At { x: isize, y: isize },
    Offset { x: isize, y: isize, from: String },
    Between { a: String, b: String },
}

fn parse_coordinates(pair: &str) -> (isize, isize) {
    let (x, y) = pair.split_once(',').expect("expected x,y");
    (x.parse().expect("invalid x"), y.parse().expect("invalid y"))
}

fn parse_instructions(input: &str) -> impl Iterator<Item = (String, Instruction)> + '_ {
    input.lines().map(|line| {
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
