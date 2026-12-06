use std::{collections::HashMap, error::Error, fs::read_to_string, path::PathBuf};

use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    input_file: PathBuf,
}

fn read_input(input_file: PathBuf) -> Result<HashMap<i32, usize>, Box<dyn Error>> {
    let id_map = HashMap::new();
    read_to_string(input_file)?
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .try_fold(id_map, |mut id_map, line| {
            add_count(&mut id_map, line.parse()?);
            Ok(id_map)
        })
}

fn add_count(id_map: &mut HashMap<i32, usize>, id: i32) {
    *id_map.entry(id).or_insert(0) += 1;
}

fn sorted_ids(id_map: HashMap<i32, usize>) -> Vec<(i32, usize)> {
    let mut sorted_ids: Vec<_> = id_map.into_iter().collect();
    sorted_ids.sort_by(|a, b| b.1.cmp(&a.1));
    sorted_ids
}

fn top_n_ids_product(sorted_ids: &[(i32, usize)], n: usize) -> i32 {
    sorted_ids.iter().take(n).map(|&(id, _)| id).product()
}

fn bottom_n_ids_product(sorted_ids: &[(i32, usize)], n: usize) -> i32 {
    sorted_ids.iter().rev().take(n).map(|&(id, _)| id).product()
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let id_map = read_input(cli.input_file)?;
    let sorted_ids = sorted_ids(id_map);
    println!("part1: {}", top_n_ids_product(&sorted_ids, 3));
    println!("part2: {}", bottom_n_ids_product(&sorted_ids, 3));
    Ok(())
}
