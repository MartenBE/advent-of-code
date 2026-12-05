use aoc::result_printer::print_results;

const ACTUAL: &str = include_str!("../input/actual.txt");

// Solution 4.1
fn count_accessible_rolls(map: &Vec<Vec<bool>>) -> u32 {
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
fn count_removable_rolls(map: &mut Vec<Vec<bool>>) -> u32 {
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

fn parse_map(contents: &str) -> Vec<Vec<bool>> {
    contents
        .trim_end()
        .lines()
        .map(|line| line.chars().map(|char| char == '@').collect())
        .collect()
}

fn accessible_rolls(contents: &str) -> u32 {
    count_accessible_rolls(&parse_map(contents))
}

fn removable_rolls(contents: &str) -> u32 {
    count_removable_rolls(&mut parse_map(contents))
}

fn main() {
    print_results(|| accessible_rolls(ACTUAL), || removable_rolls(ACTUAL));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt");

    #[test]
    fn example_1() {
        assert_eq!(accessible_rolls(EXAMPLE), 13);
    }

    #[test]
    fn actual_1() {
        assert_eq!(accessible_rolls(ACTUAL), 1543);
    }

    #[test]
    fn example_2() {
        assert_eq!(removable_rolls(EXAMPLE), 43);
    }

    #[test]
    fn actual_2() {
        assert_eq!(removable_rolls(ACTUAL), 9038);
    }
}
