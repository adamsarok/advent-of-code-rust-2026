use advent_of_code::Point;
use std::collections::{HashMap, HashSet};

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
    let corners = get_corners(&graph);
    let size = graph.keys().max().unwrap() + 1; // node IDs are not contiguous
    let mut distances_corner1 = vec![usize::MAX; size];
    distances_corner1[corners[0]] = 0;
    fill_distances(&graph, &corners[0], 1, &mut distances_corner1);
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
    let mut distances_corner2 = vec![usize::MAX; size];
    distances_corner2[corner2] = 0;
    fill_distances(&graph, &corner2, 1, &mut distances_corner2);
    let center = distances_corner1
        .iter()
        .zip(distances_corner2.iter())
        .position(|(&x, &y)| x == distance_to_center && y == distance_to_center)
        .unwrap();
    Some(center as u64)
}

fn get_corners(graph: &HashMap<usize, HashSet<usize>>) -> Vec<usize> {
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
        let split = line.split_once('-').unwrap();
        let key = split.0.parse::<usize>().unwrap();
        let neighbours: Vec<usize> = split
            .1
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

pub fn part_two(input: &str) -> Option<u64> {
    let graph = build_graph(input);
    let corners = get_corners(&graph);
    let size = graph.keys().max().unwrap() + 1;
    let mut candidates: HashMap<usize, HashSet<Point>> = HashMap::new();
    /*
    1. Pick a candidate (x, y) for the top-left corner.
    2. Check whether the other three corners have candidates at:
    - (x + square_size, y)
    - (x, y + square_size)
    - (x + square_size, y + square_size)
    */
    let mut square_size = 0i64;
    for &c in &corners {
        let mut distances = vec![usize::MAX; size];
        distances[c] = 0;
        fill_distances(&graph, &c, 1, &mut distances);
        square_size = corners
            .iter()
            .filter(|&&other| other != c)
            .map(|&other| distances[other])
            .min()
            .unwrap() as i64;
        let p1 = get_points_at_distance(Point { x: 47, y: 30 }, distances[1] as i64);
        let p2 = get_points_at_distance(Point { x: 29, y: 59 }, distances[2] as i64);
        let p3 = get_points_at_distance(Point { x: 56, y: 35 }, distances[3] as i64);
        let intersection: HashSet<Point> = p1
            .intersection(&p2)
            .filter(|p| p3.contains(*p))
            .copied()
            .collect();
        candidates.insert(c, intersection);
        //which coordinate is at d1 from l1, d2 from l2, d3 from l3?
    }
    let square = find_square(candidates, square_size).unwrap();
    let mut distances_2026 = vec![usize::MAX; size];
    distances_2026[2026] = 0;
    fill_distances(&graph, &2026, 1, &mut distances_2026);
    let distance_tl = distances_2026[square.tl_id] as i64;
    let distance_tr = distances_2026[square.tr_id] as i64;
    let x = (distance_tl - distance_tr + square_size) / 2;
    let y = distance_tl - x;
    println!("{:?},{:?}", square.tl.x + x, square.tl.y + y);
    None
}

struct Square {
    tl_id: usize,
    tr_id: usize,
    tl: Point,
}

fn find_square(candidates: HashMap<usize, HashSet<Point>>, square_size: i64) -> Option<Square> {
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

fn get_points_at_distance(point: Point, distance: i64) -> HashSet<Point> {
    let mut result: HashSet<Point> = HashSet::new();
    for x in -distance..=distance {
        for y in -distance..=distance {
            if x.abs() + y.abs() == distance {
                result.insert(Point {
                    x: point.x + x,
                    y: point.y + y,
                });
            }
        }
    }
    result
}

fn fill_distances(graph: &Graph, from: &usize, distance: usize, distances: &mut [usize]) {
    for &n in &graph[from] {
        if distance < distances[n] {
            distances[n] = distance;
            fill_distances(graph, &n, distance + 1, distances);
        }
    }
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
