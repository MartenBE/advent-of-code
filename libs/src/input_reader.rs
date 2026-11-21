use std::{fs, io};

pub fn read_delimited_file(file_path: &str, delimiter: &str) -> io::Result<Vec<Vec<String>>> {
    let content = match fs::read_to_string(file_path) {
        Ok(text) => text,
        Err(error) => return Err(error),
    };

    Ok(content
        .lines()
        .map(|line| line.split_terminator(delimiter).map(String::from).collect())
        .collect())
}
