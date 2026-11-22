use std::fs;

pub fn read_file(file_path: &str) -> String {
    let input = fs::read_to_string(file_path).expect("failed to read input file");

    input.trim_end().to_string()
}

pub fn read_delimited_file(file_path: &str, delimiter: &str) -> Vec<Vec<String>> {
    read_file(file_path)
        .lines()
        .map(|line| line.split_terminator(delimiter).map(String::from).collect())
        .collect()
}
