use clap::Parser;
use std::{collections::HashMap, error::Error, fs::read_to_string, path::PathBuf};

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

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let input_str = read_to_string(cli.input_file)?;
    let parsed_input = parsed_input(input_str);
    println!("{:?}", parsed_input);
    Ok(())
}
