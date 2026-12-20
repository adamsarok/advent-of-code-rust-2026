use advent_of_code::Point;
use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(6);

/*

2 connections -> corner
3 connections -> side
4 connections -> internal

1. Find shortest paths between corners to figure out where they are in the square
2. Find the point thats rectangle size distance to two adjacent corners = (equidistant from all corners)

1 & 2 can all be solved by building a matrix of distances

*/

type Graph = HashMap<usize, HashSet<usize>>;

pub fn part_one(input: &str) -> Option<u64> {
    let graph = build_graph(input);
    let corners = corners(&graph);
    let distances_corner1 = distances_from(&graph, corners[0]);
    let distance_to_center = distances_corner1
        .iter()
        .filter(|&&x| x < usize::MAX)
        .max()
        .unwrap()
        / 2;
    let corner2 = corners
        .iter()
        .copied()
        .find(|&c| distances_corner1[c] == distance_to_center)
        .unwrap();
    let distances_corner2 = distances_from(&graph, corner2);
    let center = distances_corner1
        .iter()
        .zip(distances_corner2.iter())
        .position(|(&x, &y)| x == distance_to_center && y == distance_to_center)
        .unwrap();
    Some(center as u64)
}

fn corners(graph: &Graph) -> Vec<usize> {
    let corners: Vec<usize> = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    corners
}

fn build_graph(input: &str) -> Graph {
    let mut graph: Graph = HashMap::new();
    for line in input.lines() {
        let (key, neighbours) = line.split_once('-').unwrap();
        let key = key.parse::<usize>().unwrap();
        let neighbours: Vec<usize> = neighbours
            .split(',')
            .map(|x| x.parse::<usize>().unwrap())
            .collect();
        append_bidirectional(&mut graph, key, &neighbours);
    }
    graph
}

/*
The light with ID 1 goes at coordinates 47,30.
The light with ID 2 goes at coordinates 29,59.
The light with ID 3 goes at coordinates 56,35.

Place each corner at 0:0 and check if IDs 1,2,3 have the correct manhattan distance.
...none of the corners are at 0:0, there is an offset :-D
*/

pub fn part_two(input: &str) -> Option<String> {
    let graph = build_graph(input);
    let corners = corners(&graph);
    let mut candidates: HashMap<usize, HashSet<Point>> = HashMap::new();
    /*
    1. Pick a candidate (x, y) for the top-left corner.
    2. Check whether the other three corners have candidates at:
    - (x + square_size, y)
    - (x, y + square_size)
    - (x + square_size, y + square_size)
    */
    let mut square_size = 0isize;
    for &c in &corners {
        let distances = distances_from(&graph, c);
        square_size = corners
            .iter()
            .filter(|&&other| other != c)
            .map(|&other| distances[other])
            .min()
            .unwrap() as isize;
        let p1 = points_at_distance(Point { x: 47, y: 30 }, distances[1] as isize);
        let p2 = points_at_distance(Point { x: 29, y: 59 }, distances[2] as isize);
        let p3 = points_at_distance(Point { x: 56, y: 35 }, distances[3] as isize);
        let intersection: HashSet<Point> = p1
            .intersection(&p2)
            .filter(|p| p3.contains(*p))
            .copied()
            .collect();
        candidates.insert(c, intersection);
        //which coordinate is at d1 from l1, d2 from l2, d3 from l3?
    }
    let square = find_square(candidates, square_size)?;
    let distances_2026 = distances_from(&graph, 2026);
    let distance_tl = distances_2026[square.tl_id] as isize;
    let distance_tr = distances_2026[square.tr_id] as isize;
    let x = (distance_tl - distance_tr + square_size) / 2;
    let y = distance_tl - x;
    Some(format!("{},{}", square.tl.x + x, square.tl.y + y))
}

struct Square {
    tl_id: usize,
    tr_id: usize,
    tl: Point,
}

fn find_square(candidates: HashMap<usize, HashSet<Point>>, square_size: isize) -> Option<Square> {
    for (&tl_id, tl_points) in &candidates {
        for tl in tl_points {
            let tr = Point {
                x: tl.x + square_size,
                y: tl.y,
            };
            let bl = Point {
                x: tl.x,
                y: tl.y + square_size,
            };
            for (&tr_id, tr_points) in &candidates {
                if tr_id == tl_id || !tr_points.contains(&tr) {
                    continue;
                }

                for (&bl_id, bl_points) in &candidates {
                    if bl_id == tl_id || bl_id == tr_id || !bl_points.contains(&bl) {
                        continue;
                    }

                    return Some(Square {
                        tl_id,
                        tr_id,
                        tl: *tl,
                    });
                }
            }
        }
    }
    None
}

fn points_at_distance(point: Point, distance: isize) -> HashSet<Point> {
    let mut result = HashSet::new();

    for dx in -distance..=distance {
        let offset_y: isize = distance - dx.abs();

        for dy in [offset_y, -offset_y] {
            result.insert(Point {
                x: point.x + dx,
                y: point.y + dy,
            });
        }
    }

    result
}

fn distances_from(graph: &Graph, start: usize) -> Vec<usize> {
    let size = graph.keys().max().unwrap() + 1;
    let mut distances = vec![usize::MAX; size];
    let mut queue = VecDeque::from([start]);

    distances[start] = 0;

    while let Some(node) = queue.pop_front() {
        for &neighbour in &graph[&node] {
            if distances[neighbour] == usize::MAX {
                distances[neighbour] = distances[node] + 1;
                queue.push_back(neighbour);
            }
        }
    }

    distances
}

// always use the least restrictive type - by default pass &[] instead of Vec
fn append_bidirectional(graph: &mut Graph, key: usize, neighbours: &[usize]) {
    graph.entry(key).or_default().extend(neighbours);
    for &n in neighbours {
        graph.entry(n).or_default().insert(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
