

impl Safe {
    pub fn rotate(&mut self, direction: char, amount: i16) -> u16 {
        // Handle multiple full rotations in a single turn (e.g. R1000)
        let mut amount_passed_zeroes: u16 = (amount / self.size).abs() as u16;
        let smallest_amount = amount.rem_euclid(self.size);

        let new_number: i16;
        if direction == 'L' {
            new_number = self.value - smallest_amount;
        } else // Direction == 'R'
        {
            new_number = self.value + smallest_amount;
        }

        if self.value != 0
            && self.value != self.size
            && new_number != 0
            && new_number != self.size // Don't count a pass when starting or landing on 0
        {

            // If out of [0, size] we have an under-/overflow and thus pass 0
            if new_number < 0 || new_number >= self.size {
                amount_passed_zeroes += 1;
            }
        }

        self.value = new_number.rem_euclid(self.size);
        return amount_passed_zeroes;
    }
}
