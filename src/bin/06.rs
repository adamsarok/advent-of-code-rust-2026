use std::collections::{HashMap, HashSet};

advent_of_code::solution!(6);

/*
6-9,8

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
    let distance_to_center = distances_corner1.iter().filter(|&&x| x < usize::MAX).max().unwrap() / 2;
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
...none of the corners are at 0:0 there is an offset :-D
*/

pub fn part_two(input: &str) -> Option<u64> {
    let graph = build_graph(input);
    let corners = get_corners(&graph);
    let dist1 = 47usize + 30;
    let dist2 = 29usize + 59;
    let dist3 = 56usize + 35;
    let size = graph.keys().max().unwrap() + 1;
    for c in corners {
        println!("Checking if {c} is at 0:0");
        let mut distances = vec![usize::MAX; size];
        distances[c] = 0;
        fill_distances(&graph, &c, 1, &mut distances);
        println!("{c}: {:?} {:?} {:?}", distances[1], distances[2], distances[3]);
        if distances[1] == dist1 && distances[2] == dist2 && distances[3] == dist3 {
            println!("{c} is at 0:0");
        }
    }
    None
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
