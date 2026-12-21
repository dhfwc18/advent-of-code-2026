use std::collections::HashSet;

use itertools::Itertools;

use crate::buttons::Buttons;

pub fn multi_size_combinations<T: Copy>(members: &[T], max_size: usize) -> Vec<Vec<T>> {
    let mut curr_size = max_size;
    let mut output: Vec<Vec<T>> = Vec::new();
    loop {
        let new = combinations(members, curr_size);
        output.extend(new);
        if curr_size > 0 {
            curr_size -= 1;
        } else {
            break;
        }
    }
    output
}

pub fn combinations<T: Copy>(members: &[T], size: usize) -> Vec<Vec<T>> {
    (0..size)
        .map(|_| members.iter().copied())
        .multi_cartesian_product()
        .collect()
}

pub fn apply_combinations(combinations: &[Vec<Buttons>]) -> HashSet<i32> {
    combinations
        .iter()
        .fold(HashSet::<i32>::new(), |mut set, combination| {
            let new = apply_combination(combination);
            set.insert(new);
            set
        })
}

pub fn apply_combination(combination: &[Buttons]) -> i32 {
    combination.iter().fold(0, |tab, button| button.apply(&tab))
}
