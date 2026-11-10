pub fn insertion_sort(slice: &mut [i32], steps: usize) {

    for i in 0..slice.len().min(steps)
    {
        let mut j = i+1;
        while j > 0 && slice[j - 1] > slice[j] {
            slice.swap(j-1, j);
            j-=1;
        }
    }


}
