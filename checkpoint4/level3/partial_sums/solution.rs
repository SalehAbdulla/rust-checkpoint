// Reference solution — copy into src/lib.rs.

pub fn parts_sums(arr: &[u64]) -> Vec<u64> {
    (0..=arr.len())
        .map(|i| arr[..arr.len() - i].iter().sum())
        .collect()
}
