use std::{collections::HashMap, error::Error, fs::read_to_string, path::PathBuf};

use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    input_file: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

fn find_square(
    parsed_map: &HashMap<(usize, usize), Content>,
    num_rows: usize,
    num_cols: usize,
) -> usize {
    let mut total = 0;
    for i in 0..num_rows {
        for j in 0..num_cols {
            let target = parsed_map.get(&(i, j));
            if target == Some(&Content::Tree) {
                total += num_square(parsed_map, i, j, &1);
            }
        }
    }
    total
}

fn num_square(
    parsed_map: &HashMap<(usize, usize), Content>,
    row: usize,
    col: usize,
    param: &usize,
) -> usize {
    if parsed_map.get(&(row, col)) != Some(&Content::Tree) {
        return 0;
    }

    let other_coords = other_coords_in_square(&(row, col), *param);
    let (is_square, is_out) =
        other_coords
            .iter()
            .fold((true, false), |(is_square, is_out), coord| {
                let mut is_tree = false;
                let mut out_of_bound = false;
                if parsed_map.get(&coord) == Some(&Content::Tree) {
                    is_tree = true;
                }
                if parsed_map.get(&coord).is_none() {
                    out_of_bound = true;
                }
                (is_square && is_tree, is_out || out_of_bound)
            });
    if is_out {
        return 0;
    }

    let new_param = param + 1;
    if is_square {
        1 + num_square(parsed_map, row, col, &new_param)
    } else {
        num_square(parsed_map, row, col, &new_param)
    }
}

fn other_coords_in_square(s_point: &(usize, usize), width: usize) -> Vec<(usize, usize)> {
    let mut coords = Vec::new();
    coords.push((s_point.0, s_point.1 + width));
    coords.push((s_point.0 + width, s_point.1));
    coords.push((s_point.0 + width, s_point.1 + width));
    coords
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let inputs = read_to_string(cli.input_file)?;
    let (parsed_map, num_rows, num_cols) = parsed_map_and_dim(&inputs)?;

    println!("answer: {:?}", find_square(&parsed_map, num_rows, num_cols));
    Ok(())
}
