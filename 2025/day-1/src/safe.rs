pub struct Safe {
    pub value: i16,
    pub size: i16,
}

impl Safe {
    pub fn rotate(&mut self, direction: char, amount: i16) -> u16 {
        let mut amount_passed_zeroes: u16 = 0;

        if direction == 'L' {
            for i in 0..amount {
                self.value = (self.value - 1).rem_euclid(self.size);
                if i > 0 && i < (amount - 1) && self.value == 0 {
                    amount_passed_zeroes += 1;
                }
            }
        } else
        /* Direction == 'R' */
        {
            for i in 0..amount {
                self.value = (self.value + 1).rem_euclid(self.size);
                if i > 0 && i < (amount - 1) && self.value == 0 {
                    amount_passed_zeroes += 1;
                }
            }
        }

        return amount_passed_zeroes;
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_rotate_within_interval() {
        let mut safe = Safe { value: 2, size: 4 };

        let mut amount_passed_zeroes = safe.rotate('L', 1);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 0);

        safe = Safe { value: 2, size: 4 };

        amount_passed_zeroes = safe.rotate('R', 1);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_from_0() {
        let mut safe = Safe { value: 0, size: 4 };

        let mut amount_passed_zeroes = safe.rotate('L', 2);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 0);

        safe = Safe { value: 0, size: 4 };

        amount_passed_zeroes = safe.rotate('R', 2);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_to_0() {
        let mut safe = Safe { value: 2, size: 4 };

        let mut amount_passed_zeroes = safe.rotate('L', 2);
        assert_eq!(safe.value, 0);
        assert_eq!(amount_passed_zeroes, 0);

        safe = Safe { value: 2, size: 4 };

        amount_passed_zeroes = safe.rotate('R', 2);
        assert_eq!(safe.value, 0);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_overflow_underflow() {
        let mut safe = Safe { value: 2, size: 4 };

        let mut amount_passed_zeroes = safe.rotate('L', 3);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 1);

        safe = Safe { value: 2, size: 4 };

        amount_passed_zeroes = safe.rotate('R', 3);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 1);

        safe = Safe { value: 2, size: 4 };

        amount_passed_zeroes = safe.rotate('L', 5);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 1);

        safe = Safe { value: 2, size: 4 };

        amount_passed_zeroes = safe.rotate('R', 5);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 1);
    }

    #[test]
    fn test_rotate_overflow_underflow_multiple_rotations() {
        let mut safe = Safe { value: 2, size: 4 };

        let mut amount_passed_zeroes = safe.rotate('L', 7);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 2);

        safe = Safe { value: 2, size: 4 };

        amount_passed_zeroes = safe.rotate('R', 7);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 2);
    }

    #[test]
    fn test_rotate_overflow_underflow_multiple_rotations_from_0() {
        let mut safe = Safe { value: 0, size: 4 };

        let mut amount_passed_zeroes = safe.rotate('L', 10);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 2);

        safe = Safe { value: 0, size: 4 };

        amount_passed_zeroes = safe.rotate('R', 10);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 2);
    }

    #[test]
    fn test_rotate_overflow_underflow_multiple_rotations_to_0() {
        let mut safe = Safe { value: 2, size: 4 };

        let mut amount_passed_zeroes = safe.rotate('L', 10);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 2);

        safe = Safe { value: 2, size: 4 };

        amount_passed_zeroes = safe.rotate('R', 10);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 2);
    }
}
