fn partition(arr : &mut [i32]) -> usize{
    let last = arr.len() - 1;
    let pivot = arr[last];
    let mut i = 0;
    for j in 0..last{
        if arr[j] <= pivot{
            arr.swap(i,j);
            i += 1;

        }
    }
    arr.swap(i,last);
    i
}

pub fn quicksort(arr: &mut [i32]) {
    if arr.len() <= 1 {return;}

    let p = partition(arr);
    let (left,right_with_pivot) = arr.split_at_mut(p);
    let (_,right) = right_with_pivot.split_first_mut().unwrap();
    quicksort(left);
    quicksort(right);

}
