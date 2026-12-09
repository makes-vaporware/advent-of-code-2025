use std::collections::HashSet;

use itertools::Itertools;

use crate::helpers::{self, euclidean_distance_3d};

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);

    let mut nodes = Vec::new();

    for line in input.lines() {
        let coords: Vec<i64> = line
            .split(',')
            .filter_map(|n| n.parse::<i64>().ok())
            .collect();
        nodes.push((coords[0], coords[1], coords[2]));
    }

    let mut pair_lengths = Vec::new();

    for i in 0..nodes.len() {
        for j in i + 1..nodes.len() {
            pair_lengths.push((
                nodes[i],
                nodes[j],
                euclidean_distance_3d(nodes[i], nodes[j]),
            ));
        }
    }

    pair_lengths.sort_by(|a, b| a.2.total_cmp(&b.2));

    let n_pairs = if filename == "08X" { 12 } else { 1000 };

    let first_nth_pairs = &pair_lengths[..n_pairs];

    let mut groups: Vec<HashSet<(i64, i64, i64)>> = Vec::new();

    for (n1, n2, _) in first_nth_pairs {
        if let Some(g) = groups.iter_mut().find(|g| g.contains(n1) || g.contains(n2)) {
            g.insert(*n1);
            g.insert(*n2);
        } else {
            groups.push(HashSet::from([*n1, *n2]));
        }
    }

    println!("{:?}", first_nth_pairs.len());

    groups.sort_by(|a, b| b.len().cmp(&a.len()));

    let part1: i64 = groups[..3].iter().map(|g| g.len() as i64).product();

    println!(
        "{:?}",
        &groups[..3].iter().map(|g| g.len() as i64).collect_vec()
    );

    // let part1 = 0;
    let part2 = 0;

    println!("--- Running for Day 7, file: {filename}.txt ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

/*
// (x, y, z) maps to potential (group, (i, j , k))
    let mut graph: HashMap<(i32, i32, i32), Option<(i32, (i32, i32, i32))>> = HashMap::new();
    let mut groups = 0;

    // initialize graph
    for line in input.lines() {
        let coords: Vec<i32> = line
            .split(',')
            .filter_map(|n| n.parse::<i32>().ok())
            .collect();
        graph.insert((coords[0], coords[1], coords[2]), None);
    }

    // while not all nodes connected,
    while graph.values().contains(&None) {
        // find a non-connected node, i.e. value of None
        let (&k, _) = graph.iter().find(|&(_, v)| v.is_none()).unwrap(); // expect("how did the while loop fail");

        // find the closest node to this one
        // let min_distance = infinity
        // for each node in graph that's not self (i.e. not distance of 0)
        // let curr distance =
        // if curr_distance < min_distance_found
        //      update
        let mut min_distance_found = f32::INFINITY;
        let mut closest_node = (0, 0, 0);
        for (&n, _) in graph.iter() {
            if n != k {
                let curr_distance = helpers::euclidean_distance_3d(n, k);
                if curr_distance < min_distance_found {
                    min_distance_found = curr_distance;
                    closest_node = n;
                }
            }
        }

        // connect them.

        // if both are None,
        // groups ++
        // both should refer to each other. (group, coords)
        if graph.get(&closest_node).is_none() {
            groups += 1;
            graph.insert(closest_node, Some((groups, k)));
        }

        println!("{:?} {:?}", k, closest_node);
        println!("{:?}", graph);

        // println!("{:?}", graph.get(&closest_node));
        let group = graph.get(&closest_node).unwrap().unwrap().0;
        graph.insert(k, Some((group, closest_node)));
    }
    */
