use itertools::Itertools;
use std::collections::HashSet;

fn number_form(vector: &[i32]) -> i32 {
    let power = vector.len();
    let (_, total) = vector
        .iter()
        .fold((power, 0), |(mut power, mut total), multiple| {
            power -= 1;
            total += 10_i32.pow(power as u32) * multiple;
            (power, total)
        });
    total
}

fn vector_form(number: &i32) -> Vec<i32> {
    vector_from_base(number, &10)
}

fn vector_from_base(number: &i32, base: &i32) -> Vec<i32> {
    let mut max_fact = 0;
    loop {
        if number / (base).pow(max_fact) == 0 {
            break;
        }
        max_fact += 1;
    }
    let mut remainder = *number;
    let mut output: Vec<i32> = Vec::new();
    for fac in (0..max_fact).rev() {
        let factor = remainder / (base.pow(fac));
        remainder = remainder % (base.pow(fac));
        output.push(factor);
    }
    output
}

fn enter(tab: &i32, digit: &i32) -> i32 {
    if *tab == 0 {
        return *digit;
    }
    let mut vector = vector_form(tab);
    vector.push(*digit);
    number_form(&vector)
}

fn replace(tab: &i32, f_digit: &i32, t_digit: &i32) -> i32 {
    let mut vector = vector_form(tab);
    for digit in &mut vector {
        if digit == f_digit {
            *digit = *t_digit;
        }
    }
    number_form(&vector)
}

fn oct(tab: &i32) -> i32 {
    let vector = vector_from_base(tab, &8);
    number_form(&vector)
}

fn bksp(tab: &i32) -> i32 {
    let mut vector = vector_form(tab);
    vector.pop();
    number_form(&vector)
}

fn enter_ops(curr_set: &HashSet<i32>) -> HashSet<i32> {
    let mut new_items: HashSet<i32> = HashSet::new();
    for tab in curr_set {
        for i in 0..(9 + 1) {
            let new = enter(&tab, &i);
            new_items.insert(new);
        }
    }
    new_items
}

fn replace_ops(curr_set: &HashSet<i32>) -> HashSet<i32> {
    let mut new_items: HashSet<i32> = HashSet::new();
    for tab in curr_set {
        for i in 0..(9 + 1) {
            for j in 0..(9 + 1) {
                if i != j {
                    let new = replace(tab, &i, &j);
                    new_items.insert(new);
                }
            }
        }
    }
    new_items
}

fn mult_ops(curr_set: &HashSet<i32>) -> HashSet<i32> {
    let mut new_items: HashSet<i32> = HashSet::new();
    for tab in curr_set {
        for i in 0..(9 + 1) {
            let new = i * tab;
            new_items.insert(new);
        }
    }
    new_items
}

fn div_ops(curr_set: &HashSet<i32>) -> HashSet<i32> {
    let mut new_items: HashSet<i32> = HashSet::new();
    for tab in curr_set {
        for i in 1..(9 + 1) {
            let new = tab / i;
            new_items.insert(new);
        }
    }
    new_items
}

fn oct_ops(curr_set: &HashSet<i32>) -> HashSet<i32> {
    let mut new_items: HashSet<i32> = HashSet::new();
    for tab in curr_set {
        let new = oct(tab);
        new_items.insert(new);
    }
    new_items
}

fn bksp_ops(curr_set: &HashSet<i32>) -> HashSet<i32> {
    let mut new_items: HashSet<i32> = HashSet::new();
    for tab in curr_set {
        let new = bksp(tab);
        new_items.insert(new);
    }
    new_items
}

fn ops_sets<F: Copy>(ops: &[F], num: usize) -> Vec<Vec<F>> {
    (0..num)
        .map(|_| ops.iter().copied())
        .multi_cartesian_product()
        .collect()
}

fn apply_ops_sets(ops_sets: &[Vec<fn(&HashSet<i32>) -> HashSet<i32>>]) -> HashSet<i32> {
    ops_sets
        .iter()
        .fold(HashSet::<i32>::new(), |curr_set, ops_set| {
            curr_set.union(&apply_ops(ops_set)).copied().collect()
        })
}

fn apply_ops(ops_set: &[fn(&HashSet<i32>) -> HashSet<i32>]) -> HashSet<i32> {
    ops_set
        .iter()
        .fold(HashSet::from([0]), |curr_set, _ops| _ops(&curr_set))
}

fn main() {
    let all_ops: Vec<fn(&HashSet<i32>) -> HashSet<i32>> =
        vec![enter_ops, replace_ops, mult_ops, div_ops, oct_ops, bksp_ops];
    let all_ops_sets = ops_sets(&all_ops, 3);
    let all_reachables = apply_ops_sets(&all_ops_sets);
    println!("{:?}", all_reachables)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn number_form_convert_vector_to_i32() {
        let vector = vec![1, 2, 3];
        let number = number_form(&vector);
        assert_eq!(123, number, "{number} != 123")
    }

    #[test]
    fn number_form_convert_empty_vector_to_0() {
        let vector: Vec<i32> = Vec::new();
        let number = number_form(&vector);
        assert_eq!(0, number, "{number} != 0")
    }

    #[test]
    fn vector_form_convert_i32_to_vector() {
        let number = 123;
        let vector = vector_form(&number);
        assert_eq!(vec![1, 2, 3], vector, "{vector:?} != vec![1, 2, 3]")
    }

    #[test]
    fn test_number_vector_round_trip_equals() {
        let number = 123;
        let vector = vector_form(&number);
        let same_number = number_form(&vector);
        assert_eq!(same_number, number, "{same_number} != {number}")
    }

    #[test]
    fn test_enter_from_0_create_digit_correctly() {
        let number = 0;
        let new = enter(&number, &1);
        assert_eq!(1, new, "{new} != 1")
    }

    #[test]
    fn test_enter_from_existing_add_digit_correctly() {
        let number = 12;
        let new = enter(&number, &3);
        assert_eq!(123, new, "{new} != 123")
    }

    #[test]
    fn test_replace_switch_digits_correctly() {
        let number = 123;
        let replaced = replace(&number, &2, &3);
        assert_eq!(133, replaced, "{replaced} != 133")
    }

    #[test]
    fn test_oct_convert_number_to_octal() {
        let number = 123;
        let octal = oct(&number);
        assert_eq!(173, octal, "{octal} != 173")
    }

    #[test]
    fn test_bksp_drop_last_digit_correctly() {
        let number = 123;
        let bksped = bksp(&number);
        assert_eq!(12, bksped, "{bksped} != 12")
    }
}
