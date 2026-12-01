use std::collections::HashMap;
use std::str::FromStr;

fn main() {
    let input_vector = input_reader::get_input(2026, 1, "\n");
    let mut common: HashMap<i32, i32> = HashMap::new();
    for value in input_vector.iter() {
        let count = common.entry(i32::from_str(value).unwrap_or_default()).or_insert(1);
        *count += 1;
    }
    let mut sorted: Vec<(&i32, &i32)> = common.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    let mut multiplication: i32 = 1;
    for i in 0..3 {
        println!("{:?}", sorted[i].0);
        multiplication *= sorted[i].0;
    }
    println!("{:?}", multiplication);
}
