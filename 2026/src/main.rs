mod day1;

fn read_input(filename: &str) -> String {
    std::fs::read_to_string(filename).unwrap()
}

fn main() {
    day1::part1(read_input("./src/day1/input.txt"));
    day1::part2(read_input("./src/day1/input.txt"));
}
