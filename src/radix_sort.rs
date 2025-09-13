pub fn radix_sort(arr: &mut Vec<i32>) {
    let n = arr.len();
    if n <= 1 { return; }

    let &max_val = arr.iter().max().unwrap();
    let mut exp: i32 = 1;

    while max_val / exp > 0 {
        let mut buckets: Vec<Vec<i32>> = vec![Vec::new(); 10];

        for &num in arr.iter() {
            let digit = (num / exp) % 10;
            buckets[digit as usize].push(num);
        }

        let mut i = 0;
        for b in 0..10 {
            for &val in buckets[b].iter() {
                arr[i] = val;
                i += 1;
            }
        }

        exp *= 10;
    }
}
