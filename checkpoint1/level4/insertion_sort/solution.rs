// Reference solution — copy into src/lib.rs.

pub fn insertion_sort(slice: &mut [i32], steps: usize) {
    for i in 1..slice.len().min(steps + 1) {
        let mut j = i;
        while j > 0 && slice[j - 1] > slice[j] {
            slice.swap(j - 1, j);
            j -= 1;
        }
    }
}
