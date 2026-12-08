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

fn parsed_map_and_dim(
    inputs: &str,
) -> Result<(HashMap<(usize, usize), Content>, usize, usize), Box<dyn Error>> {
    let parsed_map = HashMap::new();
    inputs.lines().enumerate().try_fold(
        (parsed_map, 0, 0),
        |(parsed_map, _num_rows, num_cols), (row, line)| {
            let (parsed_map, n_cols) = line.chars().enumerate().try_fold(
                (parsed_map, 0),
                |(mut parsed_map, _), (col, char)| {
                    let content = Content::try_from(char)?;
                    parsed_map.insert((row, col), content);
                    Ok::<_, String>((parsed_map, col + 1))
                },
            )?;
            Ok((parsed_map, row + 1, num_cols.max(n_cols)))
        },
    )
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let inputs = read_to_string(cli.input_file)?;
    let (parsed_map, num_rows, num_col) = parsed_map_and_dim(&inputs)?;
    println!("{:?}", parsed_map);
    println!("{:?}", (num_rows, num_col));
    Ok(())
}
