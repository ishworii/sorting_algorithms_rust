use std::cmp::min;

fn merge(left : Vec<i32>, right : Vec<i32>) -> Vec<i32>{
    let mut result = Vec::with_capacity(left.len() + right.len());
    let mut l = 0;
    let mut r = 0;
    while l < left.len() && r < right.len(){
        if left[l] <= right[r] {
            result.push(left[l]);
            l += 1;
        }
        else{
            result.push(right[r]);
            r += 1;
        }
    }
    result.extend_from_slice(&left[l..]);
    result.extend_from_slice(&right[r..]);
    result
}

pub fn merge_sort(arr : Vec<i32>) -> Vec<i32>{
    if arr.len() <= 1 {return arr;}
    let mid = arr.len() /  2;
    let left = merge_sort(arr[..mid].to_vec());
    let right = merge_sort(arr[mid..].to_vec());
    merge(left,right)
}

pub fn merge_sort_iterative(arr : &mut Vec<i32>) -> &mut Vec<i32>{
    let mut step = 1;
    let l = arr.len();
    while step < l{
        for i in (0..l).step_by(2 * step){
            let left_end = min(i + step,l);
            let right_end = min(i + 2 * step,l);
            if left_end >= right_end {continue;}
            let left = arr[i..left_end].to_vec();
            let right = arr[left_end..right_end].to_vec();
            let merged  = merge(left,right);
            for j in 0..merged.len(){
                arr[i + j] = merged[j];
            }
        }
        step *= 2;
    }
    arr
}