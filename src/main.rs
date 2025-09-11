use rand::Rng;
fn naive_sort(v : &mut Vec<i32>) -> i32{
    let mut swap_counter = 0 ;
    let n = v.len();
    for i in 0..n{
        for j in 0..n{
            if v[i] < v[j]{
                swap_counter += 1;
                let tmp = v[i];
                v[i] = v[j];
                v[j] = tmp;
            }
        }
    }
    swap_counter
}

fn bubble_sort(v : &mut Vec<i32>) -> i32{
    let mut swap_counter = 0;
    let n = v.len();
    for i in 0..n{
        for j in 0..(n - i - 1){
            if v[j] > v[j + 1]{
                swap_counter += 1;
                let tmp = v[j + 1];
                v[j+1] = v[j];
                v[j] = tmp;
            }
        }
    }
    swap_counter
}

fn bubble_sort_early_exit(v : &mut Vec<i32>){
    let mut swapped = false;
    let n = v.len();
    for i in 0..n{
        for j in 0..(n - i - 1){
            if v[j] > v[j + 1]{
                let tmp = v[j + 1];
                v[j+1] = v[j];
                v[j] = tmp;
                swapped = true;
            }
        }
        if !swapped {break;}
    }
}





fn main() {
    let mut  v = vec![8, 98, 77, 2, 87, 69, 11, 2, 69, 31, 20, 74, 80, 25, 29, 59, 11, 84, 33, 53, 88, 76, 41, 6, 17, 9, 73, 26, 61, 20];
    // println!("{:?}",v);
    //[8, 98, 77, 2, 87, 69, 11, 2, 69, 31, 20, 74, 80, 25, 29, 59, 11, 84, 33, 53, 88, 76, 41, 6, 17, 9, 73, 26, 61, 20]
    // Naive sort --> [2, 2, 6, 8, 9, 11, 11, 17, 20, 20, 25, 26, 29, 31, 33, 41, 53, 59, 61, 69, 69, 73, 74, 76, 77, 80, 84, 87, 88, 98] with 212 swaps
    let c = naive_sort(&mut vec![1,2,3,4,5]);
    //Bubble sort  --> [2, 2, 6, 8, 9, 11, 11, 17, 20, 20, 25, 26, 29, 31, 33, 41, 53, 59, 61, 69, 69, 73, 74, 76, 77, 80, 84, 87, 88, 98] with 227 swaps
    // let c = bubble_sort(&mut vec![1,2,3,4,5]);
    println!("Bubble sort early exit --> bubble_sort_early_exit {:?}",(&mut vec![1,2,3,4,5]));

}
