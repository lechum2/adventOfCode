fn main() {
    let forest = input_reader::get_input(2026, 3, "\n");
    let square_count = get_straight_square_count(&forest);
    println!("Total squares found: {}", square_count);
    let all_square_count = get_all_square_count(&forest);
    println!(
        "Total squares found (including rotated): {}",
        all_square_count
    );
}

fn get_all_square_count(forest: &Vec<String>) -> usize {
    let mut square_count = 0;
    for y in 0..forest.len() {
        let line = forest.iter().nth(y).unwrap();
        for x in 0..line.len() {
            if line.chars().nth(x).unwrap() != '#' {
                continue;
            }
            for nextx in (x + 1)..line.len() {
                for nexty in y..forest.len() {
                    if !is_tree(forest, nextx, nexty) {
                        continue;
                    }
                    if is_tree(forest, x - nexty + y, y + nextx - x)
                        && is_tree(forest, nextx - nexty + y, nexty + nextx - x)
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

fn is_tree(forest: &Vec<String>, x: usize, y: usize) -> bool {
    if y >= forest.len() || x >= forest.iter().nth(y).unwrap().len() {
        return false;
    }
    forest.iter().nth(y).unwrap().chars().nth(x).unwrap() == '#'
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
                    if is_tree(forest, x, y + distance) && is_tree(forest, next, y + distance) {
                        square_count += 1;
                    }
                }
            }
        }
    }
    square_count
}
