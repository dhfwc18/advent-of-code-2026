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
    rotate: bool,
) -> usize {
    let mut total = 0;
    for i in 0..num_rows {
        for j in 0..num_cols {
            let target = parsed_map.get(&(i, j));
            if target == Some(&Content::Tree) {
                total += num_square(parsed_map, i, j, &1, &rotate);
            }
        }
    }
    total
}

fn num_square(
    parsed_map: &HashMap<(usize, usize), Content>,
    row: usize,
    col: usize,
    width: &usize,
    rotate: &bool,
) -> usize {
    if parsed_map.get(&(row, col)) != Some(&Content::Tree) {
        return 0;
    }
    let (is_square, is_all_out) = check_square_and_bound(parsed_map, row, col, width, &0);

    if is_all_out {
        return 0;
    }

    let mut total = 0;
    if is_square {
        total += 1;
    }

    if *rotate {
        for r in 1..*width {
            let (is_square_r, is_all_out_r) =
                check_square_and_bound(parsed_map, row, col, width, &r);
            if is_square_r {
                total += 1;
            }
            if is_all_out_r {
                break;
            }
        }
    }

    let new_width = width + 1;
    total + num_square(parsed_map, row, col, &new_width, rotate)
}

fn check_square_and_bound(
    parsed_map: &HashMap<(usize, usize), Content>,
    row: usize,
    col: usize,
    width: &usize,
    rotation: &usize,
) -> (bool, bool) {
    let Ok(other_coords) = other_coords_in_square(&(row, col), width, rotation) else {
        return (false, true);
    };

    let (is_square, is_all_out) =
        other_coords
            .iter()
            .fold((true, true), |(is_square, is_all_out), coord| {
                let mut is_tree = false;
                let mut is_out = false;
                if parsed_map.get(&coord) == Some(&Content::Tree) {
                    is_tree = true;
                }
                if parsed_map.get(&coord).is_none() {
                    is_out = true;
                }
                (is_square && is_tree, is_all_out && is_out)
            });
    (is_square, is_all_out)
}

fn other_coords_in_square(
    s_point: &(usize, usize),
    width: &usize,
    rotation_factor: &usize,
) -> Result<Vec<(usize, usize)>, Box<dyn Error>> {
    let mut coords = Vec::new();
    if *width == 0 {
        return Err("Width must be > 0".into());
    }
    let str_oob: &str = "out of bound!";
    coords.push((
        s_point.0 + rotation_factor,
        (s_point.1 + width)
            .checked_sub(*rotation_factor)
            .ok_or(str_oob)?,
    ));
    coords.push((
        (s_point.0 + width)
            .checked_sub(*rotation_factor)
            .ok_or(str_oob)?,
        s_point.1.checked_sub(*rotation_factor).ok_or(str_oob)?,
    ));
    coords.push((
        s_point.0 + width,
        (s_point.1 + width)
            .checked_sub(2 * *rotation_factor)
            .ok_or(str_oob)?,
    ));
    Ok(coords)
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let inputs = read_to_string(cli.input_file)?;
    let (parsed_map, num_rows, num_cols) = parsed_map_and_dim(&inputs)?;

    println!(
        "part1: {:?}",
        find_square(&parsed_map, num_rows, num_cols, false)
    );
    println!(
        "part2: {:?}",
        find_square(&parsed_map, num_rows, num_cols, true)
    );
    Ok(())
}
