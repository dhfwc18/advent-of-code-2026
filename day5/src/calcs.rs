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

pub fn enter(tab: &i32, digit: &i32) -> i32 {
    if *tab == 0 {
        return *digit;
    }
    let mut vector = vector_form(tab);
    vector.push(*digit);
    number_form(&vector)
}

pub fn replace(tab: &i32, f_digit: &i32, t_digit: &i32) -> i32 {
    // Zero edge case the vector is empty and replace won't work.
    if *tab == 0 {
        return *t_digit;
    }
    let mut vector = vector_form(tab);
    for digit in &mut vector {
        if digit == f_digit {
            *digit = *t_digit;
        }
    }
    number_form(&vector)
}

pub fn oct(tab: &i32) -> i32 {
    let vector = vector_from_base(tab, &8);
    number_form(&vector)
}

pub fn bksp(tab: &i32) -> i32 {
    let mut vector = vector_form(tab);
    vector.pop();
    number_form(&vector)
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
    fn test_replace_switch_0_correctly() {
        let number = 0;
        let replaced = replace(&number, &0, &3);
        assert_eq!(3, replaced, "{replaced} != 3")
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
