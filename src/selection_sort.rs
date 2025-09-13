pub fn selection_sort(v: &mut Vec<i32>) {
    let n = v.len();
    for i in 0..n {
        let mut min_index = i;
        for j in (i + 1)..n {
            println!(
                "i = {},j= {},local min = {},v = {:?}",
                i, j, v[min_index], v
            );
            if v[j] < v[min_index] {
                min_index = j;
            }
        }
        v.swap(i, min_index);
    }
}