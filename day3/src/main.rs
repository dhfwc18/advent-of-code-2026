use std::{error::Error, path::PathBuf};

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

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    println!("{:?}", cli.input_file);
    let test = Content::try_from('.')?;
    println!("{test:?}");
    Ok(())
}
