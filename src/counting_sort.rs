pub fn counting_sort(arr : &mut Vec<i32>) -> Vec<i32>{
    let mut result = Vec::new();
    let max_val  = arr.iter().max().unwrap();
    let mut count = vec![0;(max_val + 1) as usize];

    while !arr.is_empty(){
        let n = arr.pop().unwrap();
        count[n as usize] += 1;
    }

    for i in 0..count.len(){
        while count[i] > 0{
            result.push(i as i32);
            count[i] -= 1;
        }
    }
    result
}