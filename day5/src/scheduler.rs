use std::collections::HashSet;

use crate::buttons::Buttons;

pub fn apply_schedule(
    options: &[Buttons],
    size: impl Into<Option<usize>>,
    cap: impl Into<Option<i32>>,
) -> Result<HashSet<i32>, String> {
    let size = size.into();
    let cap = cap.into();
    if size.is_none() && cap.is_none() {
        return Err("Either size or cap must be defined!".to_string());
    }
    let mut records: HashSet<i32> = HashSet::new();
    for idx in 0..options.len() {
        get_node(options, &mut records, &size, &cap, &1, &idx, &0);
    }
    Ok(records)
}

fn get_node(
    options: &[Buttons],
    records: &mut HashSet<i32>,
    size: &Option<usize>,
    cap: &Option<i32>,
    level: &usize,
    idx: &usize,
    tab: &i32,
) {
    if *level > size.unwrap_or(*level) {
        return;
    }
    let value = node_value(options, idx, tab);
    if value > cap.unwrap_or(value) {
        return;
    } else if size.is_none() && records.contains(&value) {
        return;
    } else {
        records.insert(value);
        for idx in 0..options.len() {
            get_node(options, records, size, cap, &(level + 1), &idx, &value)
        }
    }
}

fn node_value(options: &[Buttons], idx: &usize, tab: &i32) -> i32 {
    let selected = options[*idx];
    selected.apply(tab)
}
