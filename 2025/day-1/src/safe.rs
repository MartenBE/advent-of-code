pub struct Safe {
    pub value: i16,
    pub size: i16,
}

impl Safe {
    // pub fn rotate(&mut self, direction: char, amount: i16) -> u16 {
    //     // Count the number of times any click causes the dial to point at 0.
    //     let mut amount_passed_zeroes: u16 = 0;
    //
    //     let step = match direction {
    //         'L' => -1,
    //         'R' =>  1,
    //         _   => panic!("invalid direction"),
    //     };
    //
    //     for i in 0..amount {
    //         self.value = (self.value + step).rem_euclid(self.size);
    //         if self.value == 0 {
    //             amount_passed_zeroes += 1;
    //         }
    //     }
    //
    //     return amount_passed_zeroes;
    // }

    pub fn rotate(&mut self, direction: char, amount: i16) -> u16 {
        // Handle multiple full rotations in a single turn (e.g. R1000).
        let mut amount_passed_zeroes: u16 = (amount / self.size).abs() as u16;
        let smallest_amount = amount.rem_euclid(self.size);

        let new_number: i16 = match direction {
            'L' => self.value - smallest_amount,
            'R' => self.value + smallest_amount,
            _   => panic!("invalid direction"),
        };

        // - Don't count if you start from zero.
        // - If 0 then we pass 0.
        // - If out of [0, size] we have an under-/overflow and thus pass 0.
        if self.value != 0
            && (new_number <= 0 || new_number >= self.size) {
            amount_passed_zeroes += 1;
        }

        self.value = new_number.rem_euclid(self.size);
        return amount_passed_zeroes;
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_rotate_within_interval_left() {
        let mut safe = Safe { value: 2, size: 4 };

        let amount_passed_zeroes = safe.rotate('L', 1);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_within_interval_right() {
        let mut safe = Safe { value: 2, size: 4 };

        let amount_passed_zeroes = safe.rotate('R', 1);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_from_0_left() {
        let mut safe = Safe { value: 0, size: 4 };

        let amount_passed_zeroes = safe.rotate('L', 2);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_from_0_right() {
        let mut safe = Safe { value: 0, size: 4 };

        let amount_passed_zeroes = safe.rotate('R', 2);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_to_0_left() {
        let mut safe = Safe { value: 2, size: 4 };

        let amount_passed_zeroes = safe.rotate('L', 2);
        assert_eq!(safe.value, 0);
        assert_eq!(amount_passed_zeroes, 1);
    }

    #[test]
    fn test_rotate_to_0_right() {
        let mut safe = Safe { value: 2, size: 4 };

        let amount_passed_zeroes = safe.rotate('R', 2);
        assert_eq!(safe.value, 0);
        assert_eq!(amount_passed_zeroes, 1);
    }

    #[test]
    fn test_rotate_overflow_underflow_left() {
        let mut safe = Safe { value: 2, size: 4 };

        let mut amount_passed_zeroes = safe.rotate('L', 3);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 1);

        safe = Safe { value: 2, size: 4 };

        amount_passed_zeroes = safe.rotate('L', 5);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 1);
    }

    #[test]
    fn test_rotate_overflow_underflow_right() {
        let mut safe = Safe { value: 2, size: 4 };

        let mut amount_passed_zeroes = safe.rotate('R', 3);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 1);

        safe = Safe { value: 2, size: 4 };

        amount_passed_zeroes = safe.rotate('R', 5);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 1);
    }

    #[test]
    fn test_rotate_overflow_underflow_multiple_rotations_left() {
        let mut safe = Safe { value: 2, size: 4 };

        let amount_passed_zeroes = safe.rotate('L', 7);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 2);
    }

    #[test]
    fn test_rotate_overflow_underflow_multiple_rotations_right() {
        let mut safe = Safe { value: 2, size: 4 };

        let amount_passed_zeroes = safe.rotate('R', 7);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 2);
    }

    #[test]
    fn test_rotate_overflow_underflow_multiple_rotations_from_0_left() {
        let mut safe = Safe { value: 0, size: 4 };

        let amount_passed_zeroes = safe.rotate('L', 10);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 2);
    }

    #[test]
    fn test_rotate_overflow_underflow_multiple_rotations_from_0_right() {
        let mut safe = Safe { value: 0, size: 4 };

        let amount_passed_zeroes = safe.rotate('R', 10);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 2);
    }

    #[test]
    fn test_rotate_overflow_underflow_multiple_rotations_to_0_left() {
        let mut safe = Safe { value: 2, size: 4 };

        let amount_passed_zeroes = safe.rotate('L', 10);
        assert_eq!(safe.value, 0);
        assert_eq!(amount_passed_zeroes, 3);
    }

    #[test]
    fn test_rotate_overflow_underflow_multiple_rotations_to_0_right() {
        let mut safe = Safe { value: 2, size: 4 };

        let amount_passed_zeroes = safe.rotate('R', 10);
        assert_eq!(safe.value, 0);
        assert_eq!(amount_passed_zeroes, 3);
    }
}
