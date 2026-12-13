use std::{error::Error, fs::read_to_string, path::PathBuf};

use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    input_file: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Colours {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<char> for Colours {
    type Error = String;
    fn try_from(s: char) -> Result<Self, Self::Error> {
        match s {
            'r' => Ok(Colours::Red),
            'o' => Ok(Colours::Orange),
            'y' => Ok(Colours::Yellow),
            'g' => Ok(Colours::Green),
            'b' => Ok(Colours::Blue),
            'v' => Ok(Colours::Violet),
            '?' => Ok(Colours::Unknown),
            other => Err(format!("invalid instruction {other:?}")),
        }
    }
}

fn parsed_input(input_str: String) -> Result<Vec<Vec<Colours>>, Box<dyn Error>> {
    input_str.lines().try_fold(Vec::new(), |mut matrix, line| {
        let parsed_line = parsed_line(line)?;
        matrix.push(parsed_line);
        Ok(matrix)
    })
}

fn parsed_line(line: &str) -> Result<Vec<Colours>, Box<dyn Error>> {
    line.chars().try_fold(Vec::new(), |mut colours, c| {
        let colour = Colours::try_from(c)?;
        colours.push(colour);
        Ok(colours)
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let input_str = read_to_string(cli.input_file)?;
    let parsed_input = parsed_input(input_str);
    println!("{:?}", parsed_input);

    Ok(())
}
