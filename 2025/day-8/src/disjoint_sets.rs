use std::collections::HashMap;
use std::hash::Hash;

struct DisjointSets<T> {
    elements: HashMap<T, usize /* index */>,
    parents: Vec<usize>,
    ranks: Vec<usize>,
}

impl<T> DisjointSets<T>
where
    T: Eq + Hash + Clone,
{
    pub fn make_set(&mut self, element: T) {
        let index = self.parents.len();
        self.parents.push(index);
        self.ranks.push(0);
        self.elements.insert(element, index);
    }

    fn find_set(&mut self, element: &T) -> usize {
        let mut index = *(self.elements.get(element).unwrap());

        while self.parents[index] != index {
            index = self.parents[index];
        }

        index
    }
}

// #[cfg(test)]
// mod tests {
//     // Adjust this import/type name to your implementation:
//     use crate::disjoint_sets::DisjointSets; // <-- change module path if needed
//
//     fn setup_clrs_example(ds: &mut DisjointSets<char>) {
//         for ch in ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j'] {
//             ds.make_set(ch);
//         }
//
//         ds.make_union('b', 'd');
//         ds.make_union('e', 'g');
//         ds.make_union('a', 'c');
//         ds.make_union('h', 'i');
//         ds.make_union('a', 'b');
//         ds.make_union('e', 'f');
//         ds.make_union('b', 'c');
//     }
//
//     #[test]
//     fn find_connected_components_union() {
//         let mut ds = DisjointSets::<char>::new(); // change if you construct differently
//         setup_clrs_example(&mut ds);
//
//         // {{'a','b','c','d'}, {'e','f','g'}, {'h','i'}, {'j'}}
//         let a = ds.find_set('a');
//         assert_eq!(ds.find_set('a'), a);
//         assert_eq!(ds.find_set('b'), a);
//         assert_eq!(ds.find_set('c'), a);
//         assert_eq!(ds.find_set('d'), a);
//
//         let e = ds.find_set('e');
//         assert_eq!(ds.find_set('e'), e);
//         assert_eq!(ds.find_set('f'), e);
//         assert_eq!(ds.find_set('g'), e);
//
//         let h = ds.find_set('h');
//         assert_eq!(ds.find_set('h'), h);
//         assert_eq!(ds.find_set('i'), h);
//
//         let j = ds.find_set('j');
//         assert_eq!(ds.find_set('j'), j);
//     }
//
//     #[test]
//     fn amount_sets() {
//         let mut ds = DisjointSets::<char>::new(); // change if needed
//         setup_clrs_example(&mut ds);
//
//         assert_eq!(ds.amount_sets(), 4);
//     }
//
//     #[test]
//     fn weighted_union_heuristic() {
//         let mut ds = DisjointSets::<char>::new(); // change if needed
//         setup_clrs_example(&mut ds);
//
//         ds.make_union('e', 'd');
//
//         // {{'a','b','c','d','e','f','g'}, {'h','i'}, {'j'}}
//         let a = ds.find_set('a');
//         assert_eq!(ds.find_set('a'), a);
//         assert_eq!(ds.find_set('b'), a);
//         assert_eq!(ds.find_set('c'), a);
//         assert_eq!(ds.find_set('d'), a);
//         assert_eq!(ds.find_set('e'), a);
//         assert_eq!(ds.find_set('f'), a);
//         assert_eq!(ds.find_set('g'), a);
//
//         let h = ds.find_set('h');
//         assert_eq!(ds.find_set('h'), h);
//         assert_eq!(ds.find_set('i'), h);
//
//         let j = ds.find_set('j');
//         assert_eq!(ds.find_set('j'), j);
//     }
// }
