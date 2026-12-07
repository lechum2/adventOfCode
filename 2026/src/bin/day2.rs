use std::collections::HashMap;

const SEQUENCE: &str = "roygbv";
const START_POSITION: char = 'r';

fn main() {
    let input_vector = input_reader::get_input(2026, 2, "\n");
    let original_program = &input_vector[0];
    let total_distance = get_total_distance(original_program);
    println!("Total distance for input is: {}", total_distance);

    let rearranged_program = rearange_for_highest_distance(original_program);
    let total_distance_rearranged = get_total_distance(&rearranged_program);
    println!(
        "Total distance for rearranged input is: {}",
        total_distance_rearranged
    );
}

fn rearange_for_highest_distance(program: &str) -> String {
    let mut waypoints: HashMap<char, i32> = HashMap::new();
    for waypoint in program.chars() {
        let count = waypoints.entry(waypoint).or_insert(1);
        *count += 1;
    }
    let mut resulting_program = String::new();
    for _num in 1..*waypoints.get(&START_POSITION).unwrap() {
        resulting_program.push(START_POSITION);
    }
    let after_start_sequence = SEQUENCE.chars().filter(|c| *c != START_POSITION);
    for way in after_start_sequence.rev() {
        if !waypoints.contains_key(&way) {
            continue;
        }
        for _num in 1..*waypoints.get(&way).unwrap() {
            resulting_program.push(way);
        }
    }
    resulting_program
}

fn get_total_distance(input: &str) -> i32 {
    let mut start_position = START_POSITION;
    let mut total_distance = 0;
    for c in input.chars() {
        let distance = get_distance(start_position, c);
        total_distance += distance;
        start_position = c;
    }
    total_distance
}

fn get_distance(left: char, right: char) -> i32 {
    let sequence = SEQUENCE;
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

    #[test]
    fn rearange_for_highest_distance_test() {
        let result = super::rearange_for_highest_distance("vrvbvg");
        assert_eq!(result, "rvvvbg");
    }
}
