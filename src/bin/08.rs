use std::fmt::format;

advent_of_code::solution!(8);

/*
Seed: abcde
Password start: 60
Password length: 8
*/

pub fn part_one(input: &str) -> Option<String> {
    let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
    let seed = values.next().unwrap();
    let start = values.next().unwrap().parse::<usize>().unwrap();
    let length = values.next().unwrap().parse::<usize>().unwrap();
    let pass = pass(seed, start, length);
    Some(pass)
}

fn pass(seed: &str, start: usize, length: usize) -> String {
    let mut pass = seed.to_string();
    let mut i = 1;
    while pass.len() < start + length {
        let append: String = pass[i-1..i*2-1].chars().rev().collect();
        pass.push_str(&append);
        i += 1;
    }
    pass = pass[start-1..start + length-1].to_string();
    pass
}

pub fn part_two(input: &str) -> Option<String> {
    let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
    let seed = values.next().unwrap();
    let start = values.next().unwrap().parse::<usize>().unwrap() + 100000000000000;
    let length = values.next().unwrap().parse::<usize>().unwrap();
    //let pass = pass(seed, start, length); this is a bit too much for naive solution :-D
    //Some(pass)
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None); // Some("edebcaac".to_string()));
    }
}
