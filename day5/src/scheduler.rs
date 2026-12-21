use std::collections::HashSet;

use crate::buttons::Buttons;

pub fn apply_schedule(
    options: &[Buttons],
    size: impl Into<Option<usize>>,
    cap: impl Into<Option<i32>>,
) -> HashSet<i32> {
    let size = size.into().unwrap_or_else(|| options.len());
    let cap = cap.into();
    let mut records: HashSet<i32> = HashSet::new();
    for idx in 0..options.len() {
        get_node(options, &mut records, &size, &cap, &1, &idx, &0);
    }
    records
}

fn get_node(
    options: &[Buttons],
    records: &mut HashSet<i32>,
    size: &usize,
    cap: &Option<i32>,
    level: &usize,
    idx: &usize,
    tab: &i32,
) {
    if *level > *size {
        return;
    }
    let value = node_value(options, idx, tab);
    if value > cap.unwrap_or(value) {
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
