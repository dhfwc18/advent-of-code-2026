use clap::Parser;
use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fs::read_to_string,
    num::ParseIntError,
    path::PathBuf,
};

#[derive(Debug, Parser)]
struct Cli {
    input_file: PathBuf,
    sup_file: PathBuf,
}

fn parsed_input(input_str: &str) -> HashMap<u32, Vec<u32>> {
    let tally: HashMap<u32, Vec<u32>> = HashMap::new();
    input_str.lines().fold(tally, |mut tally, line| {
        parsed_line(&mut tally, line);
        tally
    })
}

fn parsed_supplementary(sup_str: &str) -> Result<Vec<Vec<i32>>, ParseIntError> {
    sup_str
        .lines()
        .map(|line| {
            line.split(',')
                .map(|s| s.trim().parse::<i32>())
                .collect::<Result<Vec<i32>, _>>()
        })
        .collect()
}

fn parsed_line(tally: &mut HashMap<u32, Vec<u32>>, line: &str) {
    let mut comma_parsed: Vec<&str> = line.split(',').collect();
    let first = comma_parsed.remove(0);
    let (a, b) = first
        .split_once('-')
        .map(|(a, b)| {
            (
                a.trim().parse::<u32>().unwrap(),
                b.trim().parse::<u32>().unwrap(),
            )
        })
        .unwrap();
    let conn: Vec<u32> = comma_parsed
        .iter()
        .map(|n| n.trim().parse::<u32>().unwrap())
        .collect();
    tally_line(tally, a, b, conn);
}

fn tally_line(tally: &mut HashMap<u32, Vec<u32>>, a: u32, b: u32, a_conn: Vec<u32>) {
    create_connection(tally, a, b);
    for i in a_conn {
        create_connection(tally, a, i);
    }
}

fn create_connection(tally: &mut HashMap<u32, Vec<u32>>, a: u32, b: u32) {
    let node_a = find_or_create_node(tally, a);
    node_a.push(b);
    let node_b = find_or_create_node(tally, b);
    node_b.push(a);
}

fn find_or_create_node(tally: &mut HashMap<u32, Vec<u32>>, point: u32) -> &mut Vec<u32> {
    tally.entry(point).or_insert(Vec::<u32>::new())
}

fn is_edge(tally: &HashMap<u32, Vec<u32>>, node: &u32) -> bool {
    tally[node].len() == 3
}

/// Return a set of nodes that form a straight line from the first node, prev pair to
/// the edge of the grid.
fn straight_line_to_edge(tally: &HashMap<u32, Vec<u32>>, node: &u32, prev: &u32) -> HashSet<u32> {
    let out = HashSet::from([*node]);

    if is_edge(tally, node) {
        return out;
    }

    let next_node = next_point_in_straight_line(tally, node, prev);
    let out = out
        .union(&straight_line_to_edge(tally, next_node, node))
        .copied()
        .collect();

    out
}

fn next_point_in_straight_line<'a>(
    tally: &'a HashMap<u32, Vec<u32>>,
    node: &u32,
    prev: &u32,
) -> &'a u32 {
    let options = &tally[node];
    let prev_options = &tally[prev];
    options
        .iter()
        .filter(|next| *next != prev)
        .find(|next| !next_to_prev_options(tally, node, next, prev_options))
        .unwrap()
}

fn next_to_prev_options(
    tally: &HashMap<u32, Vec<u32>>,
    node: &u32,
    next: &u32,
    prev_options: &[u32],
) -> bool {
    let next_opts = &tally[next];
    prev_options
        .iter()
        .filter(|opt| *opt != node)
        .any(|opt| next_opts.contains(opt))
}

fn find_centre(tally: &HashMap<u32, Vec<u32>>) -> &u32 {
    let reference = tally.clone();
    tally
        .iter()
        .filter(|(_, options)| options.len() == 4)
        .find(|(node, options)| {
            options.windows(2).all(|option| {
                straight_line_to_edge(&reference, &option[0], &node).len()
                    == straight_line_to_edge(&reference, &option[1], &node).len()
            })
        })
        .map(|(node, _)| node)
        .unwrap()
}

/// Find the distances between the origin and the target
fn find_distances(tally: &HashMap<u32, Vec<u32>>, origin: &u32, target: &u32) -> Vec<i32> {
    let target_points = find_cross_points(tally, target);
    let origin_options = &tally[origin];
    let mut out = origin_options
        .iter()
        .fold(Vec::<i32>::new(), |mut distance, o_node| {
            let out = distance_to_point(tally, &target_points, o_node, origin);
            if out.is_none() {
                distance
            } else {
                distance.push(out.unwrap() as i32 + 1);
                distance
            }
        });
    if out.len() == 1 {
        out.push(0);
        out
    } else {
        out
    }
}

/// Find points in the cross spreading from the origin node to the edge of the grid
fn find_cross_points(tally: &HashMap<u32, Vec<u32>>, origin: &u32) -> HashSet<u32> {
    let options = &tally[origin];
    options.iter().fold(HashSet::<u32>::new(), |points, node| {
        let direction_p = straight_line_to_edge(tally, node, origin);
        let points = points.union(&direction_p).copied().collect();
        points
    })
}

fn distance_to_point(
    tally: &HashMap<u32, Vec<u32>>,
    target_points: &HashSet<u32>,
    node: &u32,
    prev: &u32,
) -> Option<usize> {
    if is_edge(tally, node) && !target_points.contains(node) {
        return None;
    }
    if target_points.contains(node) {
        return Some(0);
    }

    let next = next_point_in_straight_line(tally, node, prev);

    let out = distance_to_point(tally, target_points, next, node);
    if out.is_none() {
        out
    } else {
        Some(out.unwrap() + 1)
    }
}

fn points_in_radius(distances: &[i32], origin_coords: &[i32]) -> HashSet<Vec<i32>> {
    let mut f_set = points_in_rotation(distances, origin_coords);
    let rev_d: Vec<i32> = distances.iter().rev().copied().collect();
    let r_set = points_in_rotation(&rev_d, origin_coords);
    f_set.extend(r_set);
    f_set
}

fn points_in_rotation(distances: &[i32], origin_coords: &[i32]) -> HashSet<Vec<i32>> {
    let orientations = vec![vec![1, 1], vec![-1, 1], vec![1, -1], vec![-1, -1]];
    orientations
        .iter()
        .fold(HashSet::<Vec<i32>>::new(), |mut set, orientation| {
            let movement: Vec<i32> = distances
                .iter()
                .zip(orientation)
                .map(|(d, o)| d * o)
                .collect();
            let point = origin_coords
                .iter()
                .zip(movement)
                .map(|(origin, m)| origin + m)
                .collect();
            set.insert(point);
            set
        })
}

fn points_to_search(
    tally: &HashMap<u32, Vec<u32>>,
    node: &u32,
    reference: &u32,
    ref_coord: &[i32],
) -> HashSet<Vec<i32>> {
    let distances = find_distances(tally, node, reference);
    points_in_radius(&distances, ref_coord)
}

fn find_coordinates(
    tally: &HashMap<u32, Vec<u32>>,
    ref_1: &[i32],
    ref_2: &[i32],
    ref_3: &[i32],
    node: &u32,
) -> Vec<i32> {
    let r1_points = points_to_search(tally, node, &1, ref_1);
    let r2_points = points_to_search(tally, node, &2, ref_2);
    let r3_points = points_to_search(tally, node, &3, ref_3);
    r1_points
        .intersection(&r2_points)
        .find(|n| r3_points.contains(*n))
        .unwrap()
        .to_vec()
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let input_str = read_to_string(cli.input_file)?;
    let parsed_input = parsed_input(&input_str);
    let sup_str = read_to_string(cli.sup_file)?;
    let parsed_sup = parsed_supplementary(&sup_str)?;
    println!("part 1: {:?}", find_centre(&parsed_input));
    let part2_results = find_coordinates(
        &parsed_input,
        &parsed_sup[0],
        &parsed_sup[1],
        &parsed_sup[2],
        &2026,
    );

    println!("part 2: {:?}", part2_results);
    Ok(())
}
