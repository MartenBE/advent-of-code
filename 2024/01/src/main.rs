use libs::input_reader::read_delimited_file;

const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input/example.txt");

fn main() {
    let rows = read_delimited_file(EXAMPLE, "   ").unwrap();
    for row in rows.iter() {
        for field in row.iter() {
            print!("{:?} ", field);
        }
        println!();
    }

    println!();
    println!("Done");
}
