fn main() {
    let forest = input_reader::get_input(2026, 3, "\n");
    let square_count = get_straight_square_count(&forest);
    println!("Total squares found: {}", square_count);
}

fn get_all_square_count(forest: &Vec<String>) -> usize {
    let mut square_count = 0;
    for y in 0..forest.len() {
        let line = forest.iter().nth(y).unwrap();
        for x in 0..line.len() {
            if line.chars().nth(x).unwrap() != '#' {
                continue;
            }

        }
    }

    square_count
}

fn get_straight_square_count(forest: &Vec<String>) -> usize {
    let mut square_count = 0;
    for y in 0..forest.len() {
        let line = forest.iter().nth(y).unwrap();
        for x in 0..line.len() {
            if line.chars().nth(x).unwrap() != '#' {
                continue;
            }
            for next in (x + 1)..line.len() {
                if line.chars().nth(next).unwrap() == '#' {
                    let distance = next - x;
                    if y + distance >= forest.len() {
                        continue;
                    }
                    if forest
                        .iter()
                        .nth(y + distance)
                        .unwrap()
                        .chars()
                        .nth(x)
                        .unwrap()
                        == '#'
                        && forest
                            .iter()
                            .nth(y + distance)
                            .unwrap()
                            .chars()
                            .nth(next)
                            .unwrap()
                            == '#'
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }
    square_count
}
