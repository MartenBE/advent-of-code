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
                if i > 0 && self.value == 0 {
                    amount_passed_zeroes += 1;
                }
            }
        } else
        /* Direction == 'R' */
        {
            for i in 0..amount {
                self.value = (self.value + 1).rem_euclid(self.size);
                if i > 0 && self.value == 0 {
                    amount_passed_zeroes += 1;
                }
            }
        }

        if amount_passed_zeroes > 0 {
            println!("-> Passed zero {} times", amount_passed_zeroes);
        }
    
        return amount_passed_zeroes;
    }
}

// // Handle multiple full rotations in a single turn (e.g. R1000)
        // let mut current_amount_passed_zeroes: u16 = (amount / size).abs() as u16;
        // let smallest_amount = amount.rem_euclid(size);
        //
        // let mut new_number: i16;
        // if direction == 'L' {
        //     new_number = current_number - smallest_amount;
        // } else
        // /* Direction == 'R' */
        // {
        //     new_number = current_number + smallest_amount;
        // }
        //
        // if current_number != 0
        //     && current_number != size
        //     && new_number != 0
        //     && new_number != size // Don't count a pass when starting or landing on 0
        // {
        //
        //     // If out of [0, size] we have an under-/overflow and thus pass 0
        //     if new_number < 0 || new_number >= size {
        //         current_amount_passed_zeroes += 1;
        //     }
        // }
        //
        // current_number = new_number.rem_euclid(size);
        //
        // println!(
        //     "The dial is rotated {} to point at {}",
        //     line, current_number
        // );
        //
        // if current_number == 0 {
        //     println!("-> Dial is at zero");
        //     amount_exact_zeroes += 1;
        // }
        //
        // if current_amount_passed_zeroes > 0 {
        //     println!("-> Passed zero {} times", current_amount_passed_zeroes);
        //     amount_passed_zeroes += current_amount_passed_zeroes;
        // }

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_rotate_within_interval() {
        let mut safe = Safe {
            value: 2,
            size: 4,
        };

        let mut amount_passed_zeroes = safe.rotate('L', 1);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 0);

        safe = Safe {
            value: 2,
            size: 4,
        };

        amount_passed_zeroes = safe.rotate('R', 1);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_from_0() {
        let mut safe = Safe {
            value: 0,
            size: 4,
        };

        let mut amount_passed_zeroes = safe.rotate('L', 2);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 0);

        safe = Safe {
            value: 0,
            size: 4,
        };
    
        amount_passed_zeroes = safe.rotate('R', 2);
        assert_eq!(safe.value, 2);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_to_0() {
        let mut safe = Safe {
            value: 2,
            size: 4,
        };

        let mut amount_passed_zeroes = safe.rotate('L', 2);
        assert_eq!(safe.value, 0);
        assert_eq!(amount_passed_zeroes, 0);

        safe = Safe {
            value: 2,
            size: 4,
        };
    
        amount_passed_zeroes = safe.rotate('R', 2);
        assert_eq!(safe.value, 0);
        assert_eq!(amount_passed_zeroes, 0);
    }

    #[test]
    fn test_rotate_overflow_underflow() {
        let mut safe = Safe {
            value: 2,
            size: 4,
        };

        let mut amount_passed_zeroes = safe.rotate('L', 3);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 1);

        safe = Safe {
            value: 2,
            size: 4,
        };

        amount_passed_zeroes = safe.rotate('R', 3);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 1);

        safe = Safe {
            value: 2,
            size: 4,
        };

        amount_passed_zeroes = safe.rotate('L', 5);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 1);

        safe = Safe {
            value: 2,
            size: 4,
        };

        amount_passed_zeroes = safe.rotate('R', 5);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 1);
    }

    fn test_rotate_overflow_underflow_multiple_rotations() {
        let mut safe = Safe {
            value: 2,
            size: 4,
        };

        let mut amount_passed_zeroes = safe.rotate('L', 7);
        assert_eq!(safe.value, 3);
        assert_eq!(amount_passed_zeroes, 2);
        
        safe = Safe {
            value: 2,
            size: 4,
        };


        amount_passed_zeroes = safe.rotate('R', 7);
        assert_eq!(safe.value, 1);
        assert_eq!(amount_passed_zeroes, 2);
    }
}