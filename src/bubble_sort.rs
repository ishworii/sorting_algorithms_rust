pub fn bubble_sort(v: &mut Vec<i32>) -> i32 {
    let mut swap_counter = 0;
    let n = v.len();
    for i in 0..n {
        for j in 0..(n - i - 1) {
            if v[j] > v[j + 1] {
                swap_counter += 1;
                let tmp = v[j + 1];
                v[j + 1] = v[j];
                v[j] = tmp;
            }
        }
    }
    swap_counter
}

pub fn bubble_sort_early_exit(v: &mut Vec<i32>) {
    let n = v.len();
    for i in 0..n {
        let mut swapped = false;
        for j in 0..(n - i - 1) {
            if v[j] > v[j + 1] {
                let tmp = v[j + 1];
                v[j + 1] = v[j];
                v[j] = tmp;
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }
}