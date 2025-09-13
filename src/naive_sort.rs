pub fn naive_sort(v: &mut Vec<i32>) -> i32 {
    let mut swap_counter = 0;
    let n = v.len();
    for i in 0..n {
        for j in 0..n {
            if v[i] < v[j] {
                swap_counter += 1;
                let tmp = v[i];
                v[i] = v[j];
                v[j] = tmp;
            }
        }
    }
    swap_counter
}