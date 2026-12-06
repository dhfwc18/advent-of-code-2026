use std::{error::Error, path::PathBuf};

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

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    println!("{:?}", cli.input_file);
    println!("{}", distance(Colours::Blue, Colours::Red));
    println!("{}", distance(Colours::Blue, Colours::Green));
    Ok(())
}
