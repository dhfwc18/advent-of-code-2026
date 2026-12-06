use std::{error::Error, fs::read_to_string, path::PathBuf};

use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    input_file: PathBuf,
}

#[derive(Debug, Clone, Copy)]
#[repr(i32)]
enum Colours {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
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
            other => Err(format!("invalid instruction {other:?}")),
        }
    }
}

fn distance(colour1: Colours, colour2: Colours) -> i32 {
    let distance = (colour2 as i32) - (colour1 as i32);
    if distance > 0 { distance } else { 6 + distance }
}

fn process_instructions(input_file: PathBuf) -> Result<Vec<Colours>, Box<dyn Error>> {
    let colour_sequence: Vec<Colours> = read_to_string(&input_file)?
        .trim()
        .chars()
        .map(Colours::try_from)
        .collect::<Result<_, _>>()?;
    Ok(colour_sequence)
}

fn sorted_instructions(instructions: &[Colours]) -> Vec<Colours> {
    let mut sorted_instructions = instructions.to_vec();
    sorted_instructions.sort_by_key(|&c| distance(Colours::Red, c));
    sorted_instructions.reverse(); // Longest distance from Red first
    sorted_instructions
}

fn total_distance_travelled(instructions: Vec<Colours>) -> i32 {
    let (total, _) = instructions
        .iter()
        .fold((0, Colours::Red), |(total_distance, prev_colour), &c| {
            (total_distance + distance(prev_colour, c), c)
        });
    total
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let instructions = process_instructions(cli.input_file)?;
    let sorted_instructions = sorted_instructions(&instructions);
    let part1_distance = total_distance_travelled(instructions);
    let part2_distance = total_distance_travelled(sorted_instructions);
    println!("part1: {part1_distance}");
    println!("part2: {part2_distance}");
    Ok(())
}
