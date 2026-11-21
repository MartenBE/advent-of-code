const EXAMPLE: &str = include_str!("../input/example.txt");
const ACTUAL: &str = include_str!("../input/actual.txt");

// Solution 4.1
fn compute_accessible_rolls(map: &Vec<Vec<bool>>) -> u32 {
    const NEIGHBOR_OFFSETS: [(isize, isize); 8] = [
        (0, -1),  // Left
        (-1, -1), // Left-up
        (-1, 0),  // Up
        (-1, 1),  // Right-up
        (0, 1),   // Right
        (1, 1),   // Right-down
        (1, 0),   // Down
        (1, -1),  // Left-down
    ];

    let mut amount: u32 = 0;
    for r in 0..map.len() {
        for c in 0..map[r].len() {
            if map[r][c] {
                let mut sum: u32 = 0;
                for (r_offset, c_offset) in NEIGHBOR_OFFSETS {
                    let r_neighbor = r as isize + r_offset;
                    let c_neighbor = c as isize + c_offset;

                    if r_neighbor >= 0 && c_neighbor >= 0 {
                        let r_neighbor = r_neighbor as usize;
                        let c_neighbor = c_neighbor as usize;

                        if r_neighbor < map.len()
                            && c_neighbor < map[r_neighbor].len()
                            && map[r_neighbor][c_neighbor]
                        {
                            sum += 1;
                        }
                    }
                }

                if sum < 4 {
                    amount += 1;
                }
            }
        }
    }

    amount
}

// Solution 4.2
fn remove_accessible_rolls(map: &mut Vec<Vec<bool>>) -> u32 {
    const NEIGHBOR_OFFSETS: [(isize, isize); 8] = [
        (0, -1),  // Left
        (-1, -1), // Left-up
        (-1, 0),  // Up
        (-1, 1),  // Right-up
        (0, 1),   // Right
        (1, 1),   // Right-down
        (1, 0),   // Down
        (1, -1),  // Left-down
    ];

    let mut amount: u32 = 0;
    let mut has_removed = true;
    while has_removed {
        has_removed = false;
        for r in 0..map.len() {
            for c in 0..map[r].len() {
                if map[r][c] {
                    let mut sum: u32 = 0;
                    for (r_offset, c_offset) in NEIGHBOR_OFFSETS {
                        let r_neighbor = r as isize + r_offset;
                        let c_neighbor = c as isize + c_offset;

                        if r_neighbor >= 0 && c_neighbor >= 0 {
                            let r_neighbor = r_neighbor as usize;
                            let c_neighbor = c_neighbor as usize;

                            if r_neighbor < map.len()
                                && c_neighbor < map[r_neighbor].len()
                                && map[r_neighbor][c_neighbor]
                            {
                                sum += 1;
                            }
                        }
                    }

                    if sum < 4 {
                        amount += 1;
                        has_removed = true;
                        map[r][c] = false;
                    }
                }
            }
        }
    }

    amount
}

fn solve(raw_contents: &str) -> (u32, u32) {
    let trimmed_contents = raw_contents.trim_end();

    let mut map = Vec::new();

    for line in trimmed_contents.lines() {
        let mut row = Vec::new();

        for char in line.chars() {
            row.push(char == '@');
        }

        map.push(row);
    }

    let accessible_rolls_total = compute_accessible_rolls(&map);
    let removed_rolls_total = remove_accessible_rolls(&mut map);

    return (accessible_rolls_total, removed_rolls_total);
}

fn main() {
    let (example_accessible_rolls_total, example_removed_rolls_total) =
        solve(EXAMPLE);
    println!(
        "Result total accessible paper rolls example: {}",
        example_accessible_rolls_total
    );
    println!(
        "Result total removed paper rolls example: {}",
        example_removed_rolls_total
    );
    println!();

    let (actual_accessible_rolls_total, actual_removed_rolls_total) = solve(ACTUAL);
    println!(
        "Result total accessible paper rolls actual: {}",
        actual_accessible_rolls_total
    );
    println!(
        "Result total removed paper rolls actual: {}",
        actual_removed_rolls_total
    );
    println!();

    println!("Done");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), (13, 43));
    }

    #[test]
    fn actual() {
        assert_eq!(solve(ACTUAL), (1543, 9038));
    }
}
