pub struct Range {
    pub start: u64,
    pub presence: Vec<bool>,
    is_initialized: bool,
}

impl Range {
    pub fn add_range(start: u64, end: u64) -> Self {
        let size = (end - start + 1) as usize;

        Range {
            start,
            presence: vec![true; size],
        }
    }
}
