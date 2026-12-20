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

fn main() {
    let number = 123;
    let vector = vector_form(&number);
    let same_number = number_form(&vector);
    println!("{:?}", same_number)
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
}
