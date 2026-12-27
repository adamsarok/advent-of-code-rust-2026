use core::str;
use std::{
    collections::{HashMap, VecDeque},
    vec,
};

use advent_of_code::print_weights;

advent_of_code::solution!(12, 1);

/*
Assumptions:
- All rooms have openings on all sides on the centermost cell
- On a given recursion level only the centermost cell is usable - others are blocked off

1. Pre-calculate all mundane rooms, the cost for L-R, U-R etc.
   the distance between each opening.
2. Calculate recursion layer by layer, only the distance between center cells.

8 recursive + 1 mundane
*/

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Right,
    Down,
    Left,
}

#[derive(Debug, Clone)]
struct Room {
    costs: [[u64; 4]; 4],
    mundane: Vec<Vec<char>>,
    recursive: Vec<Vec<char>>,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            costs: [[u64::MAX; 4]; 4],
            mundane: Vec::new(),
            recursive: Vec::new(),
        }
    }
}

impl Room {
    fn cost(&self, from: Dir, to: Dir) -> u64 {
        self.costs[from as usize][to as usize]
    }
    fn set_cost(&mut self, from: Dir, to: Dir, cost: u64) {
        self.costs[from as usize][to as usize] = cost;
        self.costs[to as usize][from as usize] = cost;
    }
}

struct Record {
    x: usize,
    y: usize,
    steps: usize,
}

//TODO: when do we count the 1 step between rooms?

fn door(from: Dir, size: usize) -> (usize, usize) {
    match from {
        Dir::Up => (size / 2, 0),
        Dir::Right => (size - 1, size / 2),
        Dir::Down => (size / 2, size - 1),
        Dir::Left => (0, size / 2),
    }
}

fn mundane_room(input: Vec<Vec<char>>) -> Room {
    //do bfs from all 4 doors (only 3 needed)
    let mut room = Room::default();
    let center = input[0].len() / 2;
    for from in [Dir::Left, Dir::Up, Dir::Down] {
        let start = door(from, input[0].len());
        let mut weights: Vec<Vec<usize>> = input
            .iter()
            .map(|row| vec![usize::MAX; row.len()])
            .collect();
        weights[start.1][start.0] = 0;
        let mut queue: VecDeque<Record> = VecDeque::new();
        queue.push_back(Record {
            x: start.0,
            y: start.1,
            steps: 1,
        });
        while let Some(next) = queue.pop_front() {
            for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                let Some(nx) = next.x.checked_add_signed(dx) else {
                    continue;
                };
                let Some(ny) = next.y.checked_add_signed(dy) else {
                    continue;
                };
                if ny >= input.len() || nx >= input[ny].len() {
                    continue;
                }
                match input[ny][nx] {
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
                    '#' => {}
                    c => panic!("Unknown char {c}"),
                }
            }
        }
        //print_weights(&weights);
        for to in [Dir::Down, Dir::Left, Dir::Right, Dir::Up] {
            let d = door(to, input.len());
            let dist = weights[d.1][d.0];
            if dist < room.cost(from, to) as usize {
                room.set_cost(from, to, dist as u64);
            }
        }
    }
    room
}

fn dijkstra_recursive_room(rooms: Vec<Vec<Room>>) -> Room {
    panic!("not implemented")
}

fn parse_rooms(input: &str) -> HashMap<char, Room> {
    let mut rooms = HashMap::new();

    for block in input.split("Room \"").skip(1) {
        let mut sections = block.trim().split("\n\n");

        let key = sections.next().unwrap().chars().next().unwrap();

        let recursive = sections
            .next()
            .unwrap()
            .lines()
            .map(|line| line.chars().collect())
            .collect();

        let mundane = sections
            .next()
            .unwrap()
            .lines()
            .map(|line| line.chars().collect())
            .collect();

        rooms.insert(
            key,
            Room {
                recursive,
                mundane,
                ..Default::default()
            },
        );
    }

    rooms
}

pub fn part_one(input: &str) -> Option<u64> {
    let rooms = parse_rooms(input);
    for r in rooms {
        println!("{:?}", r.0);
        let mr = mundane_room(r.1.mundane);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
