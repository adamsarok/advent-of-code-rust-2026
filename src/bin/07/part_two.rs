use super::parse_instructions;
use std::collections::HashMap;

pub fn part_two(input: &str) -> Option<String> {
    let instructions: HashMap<_, _> = parse_instructions(input).collect();
    // for i in &instructions {
    //     println!("{:?}", i.1.location(&instructions));
    // }
    //1. there is no "At" instruction when starting from X
    //2. there is more than one instruction per key - which we ignored
    //3. most likely we need to solve a linear equation for X where Y,Z, etc. are instruction
    let shovel = instructions.get("X")?.location(&instructions)?;
    Some(format!("{},{}", shovel.x, shovel.y))
}
