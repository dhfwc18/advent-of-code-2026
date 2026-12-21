use std::{error::Error, fs::read_to_string, path::PathBuf};

use clap::Parser;
use day5::{buttons::Buttons, scheduler::apply_schedule};

#[derive(Debug, Parser)]
struct Cli {
    input_file: PathBuf,
}

fn parsed_inputs(raw: &str) -> Result<Vec<Buttons>, Box<dyn Error>> {
    raw.split_whitespace().map(str::parse::<Buttons>).collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let input_str = read_to_string(cli.input_file)?;
    let inputs = parsed_inputs(&input_str)?;
    let p1_results = apply_schedule(&inputs, 3, None)?;
    println!("part 1: {:?}", p1_results.iter().sum::<i32>());
    let p2_results = apply_schedule(&inputs, None, 9999)?;
    println!("part 2: {:?}", p2_results.iter().sum::<i32>());
    Ok(())
}
