advent_of_code::solution!(11);

enum Instruction {
    Addi, //Add immediate
    Rsb,  //Reverse subtract immediate
}
struct Command {
    instruction: Instruction,
    value: i64,
    condition: Option<Condition>,
}
enum ConditionOperator {
    Gt,
    Lt,
}
struct Condition {
    operator: ConditionOperator,
    value: i64,
}

//acc = acc + 48 if acc < 460
//acc = 1538 - acc
pub fn part_one(input: &str) -> Option<u64> {
    let mut commands: Vec<Command> = Vec::new();
    for line in input.lines() {
        let tokens: Vec<_> = line.split_whitespace().collect();
        match tokens.as_slice() {
            ["acc", "=", "acc", "+", value, rest @ ..] => {
                commands.push(Command {
                    instruction: Instruction::Addi,
                    value: value.parse().expect("Value NaN"),
                    condition: condition(rest),
                });
            }
            ["acc", "=", value, "-", "acc", rest @ ..] => {
                commands.push(Command {
                    instruction: Instruction::Rsb,
                    value: value.parse().expect("Value NaN"),
                    condition: condition(rest),
                });
            }
            _ => panic!("Invalid instruction: {line}"),
        }
    }
    let mut acc = 2026i64;
    for command in commands {
        if command.condition.as_ref().is_none_or(|c| match c.operator {
            ConditionOperator::Gt => acc > c.value,
            ConditionOperator::Lt => acc < c.value,
        }) {
            match command.instruction {
                Instruction::Addi => acc += command.value,
                Instruction::Rsb => acc = command.value - acc,
            }
        }
        println!("{acc}")
    }
    Some(acc.try_into().unwrap())
}

fn condition(slice: &[&str]) -> Option<Condition> {
    match slice {
        [] => None,
        ["if", "acc", operator, value] => Some(Condition {
            operator: match *operator {
                "<" => ConditionOperator::Lt,
                ">" => ConditionOperator::Gt,
                cond => panic!("Invalid condition: {cond}"),
            },
            value: value.parse().expect("Invalid condition value"),
        }),
        _ => panic!("Invalid condition: {slice:?}"),
    }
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
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
