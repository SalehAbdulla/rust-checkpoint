// Reference solution — copy into src/lib.rs.

use std::collections::BTreeSet;

pub fn flatten_tree<T: ToOwned<Owned = T>>(tree: &BTreeSet<T>) -> Vec<T> {
    tree.iter().map(|t| t.to_owned()).collect()
}
