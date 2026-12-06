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

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let inputs = read_input(cli.input_file)?;
    println!("{inputs:?}");
    Ok(())
}
