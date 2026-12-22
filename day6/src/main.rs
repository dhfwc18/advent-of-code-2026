use clap::Parser;
use std::{error::Error, fs::read_to_string, path::PathBuf};

#[derive(Debug, Parser)]
struct Cli {
    input_file: PathBuf,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let input_str = read_to_string(cli.input_file)?;
    println!("{:?}", input_str);
    Ok(())
}
