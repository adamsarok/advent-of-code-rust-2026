use std::collections::{HashMap, HashSet};

advent_of_code::solution!(6);

/*
6-9,8

2 connections -> corner
3 connections -> side
4 connections -> internal

1. Find shortest paths between corners to figure out where they are in the square
2. Starting from corners draw the square

OR

2. Find the point thats rectangle size distance to two adjacent corners = (equidistant from all corners)

1 & 2 can all be solved by building a matrix of distances between each point

*/

type Graph = HashMap<usize, HashSet<usize>>;

pub fn part_one(input: &str) -> Option<u64> {
    let mut graph: Graph = HashMap::new();
    for line in input.lines() {
        let split = line.split_once('-').unwrap();
        let key = split.0.parse::<usize>().unwrap();
        let mut neighbours: Vec<usize> = split
            .1
            .split(',')
            .map(|x| x.parse::<usize>().unwrap())
            .collect();
        append_bidirectional(&mut graph, key, &neighbours);
    }
    let corners: Vec<usize> = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    let size = graph.keys().max().unwrap() + 1; // node IDs are not contiguous
    let mut distances_corner1 = vec![usize::MAX; size];
    distances_corner1[corners[0]] = 0;
    fill_distances(&graph, &corners[0], 1, &mut distances_corner1);
    let distance_to_center = distances_corner1.iter().filter(|&&x| x < usize::MAX).max().unwrap() / 2;

    // println!("{:?}", corners);
    // println!("{:?}", distances_corner1);
    // println!("{:?}", distance_to_center);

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
    // println!("{:?}", corners);
    // println!("{:?}", distances_corner1);
    // println!("{:?}", distances_corner2);
    // println!("{:?}", graph);
    //println!("{square_size}");
    //println!("{corner2}");
    Some(center as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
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
