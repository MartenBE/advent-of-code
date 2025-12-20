use std::collections::{HashMap, HashSet};

// https://en.wikipedia.org/wiki/Disjoint-set_data_structure
pub struct DisjointSets {
    parents: Vec<usize>,
    ranks: Vec<usize>,
}

impl DisjointSets {
    pub fn new() -> Self {
        Self {
            parents: Vec::new(),
            ranks: Vec::new(),
        }
    }

    pub fn make_set(&mut self) -> usize {
        let index = self.parents.len();
        self.parents.push(index);
        self.ranks.push(0);
        index
    }

    fn find_set(&mut self, index: usize) -> usize {
        if self.parents[index] != index {
            let root_index = self.find_set(self.parents[index]);
            self.parents[index] = root_index; // Path optimization.
        }

        self.parents[index]
    }

    pub fn make_union(&mut self, element1_index: usize, element2_index: usize) {
        let root1_index = self.find_set(element1_index);
        let root2_index = self.find_set(element2_index);

        if root1_index == root2_index {
            return;
        }

        let rank1 = self.ranks[root1_index];
        let rank2 = self.ranks[root2_index];

        if rank1 > rank2 {
            self.parents[root2_index] = root1_index;
        } else {
            self.parents[root1_index] = root2_index;

            if rank1 == rank2 {
                self.ranks[root2_index] = rank2 + 1;
            }
        }
    }

    pub fn get_sets(&mut self) -> Vec<HashSet<usize>> {
        let mut sets_map: HashMap<usize, HashSet<usize>> = HashMap::new();

        for index in 0..self.parents.len() {
            let root_index = self.find_set(index);

            if !sets_map.contains_key(&root_index) {
                let mut set = HashSet::new();
                set.insert(root_index);
                sets_map.insert(root_index, set);
            }

            sets_map.get_mut(&root_index).unwrap().insert(index);
        }

        let mut result: Vec<HashSet<usize>> = Vec::new();
        for (_, set) in sets_map.into_iter() {
            result.push(set);
        }
        result
    }

    pub fn is_all_same_set(&mut self) -> bool {
        if self.parents.len() <= 1 {
            return true;
        }

        let first_root = self.find_set(0);
        for index in 1..self.parents.len() {
            if self.find_set(index) != first_root {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::disjoint_sets::DisjointSets;

    fn setup_clrs_example() -> DisjointSets {
        let mut ds: DisjointSets = DisjointSets::new();
        for _ in 0..=9 {
            // Return value is the same as index in range, so we don't need to store the returned indexes here.
            ds.make_set();
        }
        ds.make_union(1, 3);
        ds.make_union(4, 6);
        ds.make_union(0, 2);
        ds.make_union(7, 8);
        ds.make_union(0, 1);
        ds.make_union(4, 5);
        ds.make_union(1, 2);

        ds
    }

    #[test]
    fn clrs_example() {
        let mut ds = setup_clrs_example();

        // {{0, 1, 2, 3}, {4, 5, 6}, {7, 8}, {9}}
        let a = ds.find_set(0);
        assert_eq!(ds.find_set(0), a);
        assert_eq!(ds.find_set(1), a);
        assert_eq!(ds.find_set(2), a);
        assert_eq!(ds.find_set(3), a);

        let e = ds.find_set(4);
        assert_eq!(ds.find_set(4), e);
        assert_eq!(ds.find_set(5), e);
        assert_eq!(ds.find_set(6), e);

        let h = ds.find_set(7);
        assert_eq!(ds.find_set(7), h);
        assert_eq!(ds.find_set(8), h);

        let j = ds.find_set(9);
        assert_eq!(ds.find_set(9), j);
    }

    #[test]
    fn weighted_union_heuristic() {
        let mut ds = setup_clrs_example();

        ds.make_union(3, 4);

        // {{0, 1, 2, 3, 4, 5, 6}, {7, 8}, {9}}
        let a = ds.find_set(0);
        assert_eq!(ds.find_set(0), a);
        assert_eq!(ds.find_set(1), a);
        assert_eq!(ds.find_set(2), a);
        assert_eq!(ds.find_set(3), a);
        assert_eq!(ds.find_set(4), a);
        assert_eq!(ds.find_set(5), a);
        assert_eq!(ds.find_set(6), a);

        let h = ds.find_set(7);
        assert_eq!(ds.find_set(7), h);
        assert_eq!(ds.find_set(8), h);

        let j = ds.find_set(9);
        assert_eq!(ds.find_set(9), j);

        ds.make_union(7, 9);

        // {{0, 1, 2, 3, 4, 5, 6}, {7, 8, 9}}
        let a = ds.find_set(0);
        assert_eq!(ds.find_set(0), a);
        assert_eq!(ds.find_set(1), a);
        assert_eq!(ds.find_set(2), a);
        assert_eq!(ds.find_set(3), a);
        assert_eq!(ds.find_set(4), a);
        assert_eq!(ds.find_set(5), a);
        assert_eq!(ds.find_set(6), a);

        let h = ds.find_set(7);
        assert_eq!(ds.find_set(7), h);
        assert_eq!(ds.find_set(8), h);
        assert_eq!(ds.find_set(9), h);
    }
}
