use std::{error::Error, fs::read_to_string, path::PathBuf};

use clap::Parser;
use day5::buttons::Buttons;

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
    println!("{:?}", inputs);
    Ok(())
}
