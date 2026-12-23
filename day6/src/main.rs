use clap::Parser;
use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fs::read_to_string,
    path::PathBuf,
};

#[derive(Debug, Parser)]
struct Cli {
    input_file: PathBuf,
}

fn parsed_input(input_str: String) -> HashMap<u32, Vec<u32>> {
    let tally: HashMap<u32, Vec<u32>> = HashMap::new();
    input_str.lines().fold(tally, |mut tally, line| {
        parsed_line(&mut tally, line);
        tally
    })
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

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let input_str = read_to_string(cli.input_file)?;
    let parsed_input = parsed_input(input_str);
    println!("{:?}", find_centre(&parsed_input));
    Ok(())
}
