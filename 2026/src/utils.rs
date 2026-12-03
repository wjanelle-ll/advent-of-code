pub fn read_input(filename: &str) -> String {
    std::fs::read_to_string(filename).unwrap()
}
