use std::{collections::HashMap, error::Error, fs::read_to_string, path::PathBuf};

use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    input_file: PathBuf,
}

#[derive(Debug, Clone, Copy)]
enum Content {
    Space,
    Tree,
}

impl TryFrom<char> for Content {
    type Error = String;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Content::Space),
            '#' => Ok(Content::Tree),
            other => Err(format!("invalid instruction {other:?}")),
        }
    }
}

fn parsed_map(inputs: &str) -> Result<HashMap<(usize, usize), Content>, Box<dyn Error>> {
    let parsed_map = HashMap::new();
    inputs
        .lines()
        .enumerate()
        .try_fold(parsed_map, |parsed_map, (row, line)| {
            line.chars()
                .enumerate()
                .try_fold(parsed_map, |mut parsed_map, (col, char)| {
                    let content = Content::try_from(char)?;
                    parsed_map.insert((row, col), content);
                    Ok(parsed_map)
                })
        })
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let inputs = read_to_string(cli.input_file)?;
    let parsed_map = parsed_map(&inputs);
    println!("{:?}", parsed_map);
    Ok(())
}
