fn main() {
    let forest = input_reader::get_input(2026, 3, "\n");
    for line in forest {
        let trees = line.chars().filter(|c| *c == '#').count();
        println!("Trees in line: {}", trees);
    }
}
