fn main() {
    let input_vector = input_reader::get_input(2026, 2, "\n");
    let total_distance = get_total_distance(&input_vector[0]);
    println!("Total distance for input is: {}", total_distance);
}

fn get_total_distance(input: &str) -> i32 {
    let mut start_position = 'r';
    let mut total_distance = 0;
    for c in input.chars() {
        let distance = get_distance(start_position, c);
        total_distance += distance;
        start_position = c;
    }
    total_distance
}

fn get_distance(left: char, right: char) -> i32 {
    let sequence = "roygbv";
    let left_index = sequence.find(left).expect("Char is not in the sequence") as i32;
    let right_index = sequence.find(right).expect("Char is not in the sequence") as i32;
    if left_index < right_index {
        return right_index - left_index;
    } else {
        return sequence.len() as i32 - left_index + right_index;
    }
}

#[cfg(test)]
mod tests {
    use crate::get_distance;

    #[test]
    fn get_distance_when_second_after_first_in_the_sequence() {
        let result = get_distance('y', 'b');
        assert_eq!(result, 2);
    }

    #[test]
    fn get_distance_when_second_before_first_in_the_sequence() {
        let result = get_distance('g', 'r');
        assert_eq!(result, 3);
    }

    #[test]
    fn get_distance_when_same_in_the_sequence() {
        let result = get_distance('o', 'o');
        assert_eq!(result, 6);
    }
}
