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

fn min_instruction_vec(parsed_input: &Vec<Vec<Colours>>) -> Vec<usize> {
    parsed_input
        .iter()
        .map(|c_vec| min_instruction(c_vec))
        .collect()
}

fn min_instruction_oneline(parsed_input: &Vec<Vec<Colours>>) -> usize {
    let flat = parsed_input.iter().flatten().map(|c| *c).collect();
    min_instruction(&flat)
}

fn min_instruction(colour_vec: &Vec<Colours>) -> usize {
    let mut pattern: Vec<Colours> = Vec::new();
    check_pattern(&colour_vec, &mut pattern).len()
}

fn check_pattern(target: &Vec<Colours>, pattern: &mut Vec<Colours>) -> Vec<Colours> {
    let mut next = pattern.clone();

    let pat_len = pattern.len();

    if pat_len == 0 {
        next.push(target[pat_len]);
        return check_pattern(target, &mut next);
    }

    let is_match = target
        .chunks(pat_len)
        .all(|chunk| pattern.iter_mut().zip(chunk).all(|(p, t)| is_eq(*t, p)));

    if is_match {
        next
    } else {
        next.push(target[pat_len]);
        return check_pattern(target, &mut next);
    }
}

fn is_eq(t: Colours, p: &mut Colours) -> bool {
    if *p == Colours::Unknown && t != Colours::Unknown {
        *p = t;
    }
    (t == *p) || t == Colours::Unknown
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let input_str = read_to_string(cli.input_file)?;
    let parsed_input = parsed_input(input_str)?;
    let min_instruction_vec = min_instruction_vec(&parsed_input);
    let min_instruction_oneline = min_instruction_oneline(&parsed_input);
    println!("part 1: {:?}", min_instruction_vec.iter().sum::<usize>());
    println!("part 2: {:?}", min_instruction_oneline);

    Ok(())
}
