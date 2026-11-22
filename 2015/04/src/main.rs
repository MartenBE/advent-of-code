use aoc::result_printer::print_result_actual_only;

const ACTUAL: &str = "ckczppom";

fn mine_md5_5_zeros(secret_key: &str) -> u32 {
    for i in 0..u32::MAX {
        let value = format!("{secret_key}{i}");
        let digest = md5::compute(value);

        match digest.0 {
            [0, 0, 0..=0x0F, ..] => return i,
            _ => (),
        }
    }

    panic!("No acceptable hash found.")
}

fn mine_md5_6_zeros(secret_key: &str) -> u32 {
    for i in 0..u32::MAX {
        let value = format!("{secret_key}{i}");
        let digest = md5::compute(value);

        match digest.0 {
            [0, 0, 0, ..] => return i,
            _ => (),
        }
    }

    panic!("No acceptable hash found.")
}

fn main() {
    print_result_actual_only((mine_md5_5_zeros(ACTUAL), mine_md5_6_zeros(ACTUAL)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(mine_md5_5_zeros("abcdef"), 609043);
        assert_eq!(mine_md5_5_zeros("pqrstuv"), 1048970);
    }

    #[test]
    fn actual_1() {
        assert_eq!(mine_md5_5_zeros(ACTUAL), 117946);
    }

    #[test]
    fn actual_2() {
        assert_eq!(mine_md5_6_zeros(ACTUAL), 3938038);
    }
}
