#![allow(unused_imports)]
#![allow(dead_code)]
#![allow(unused_mut)]
mod naive_sort;
mod bubble_sort;
mod selection_sort;
mod insertion_sort;
mod counting_sort;

mod merge_sort;
mod quick_sort;
mod radix_sort;

use naive_sort::naive_sort;
use bubble_sort::{bubble_sort, bubble_sort_early_exit};
use selection_sort::selection_sort;
use insertion_sort::insertion_sort;
use quick_sort::quicksort;
use counting_sort::counting_sort;
use radix_sort::radix_sort;
fn main() {
    // let mut  v = vec![8, 98, 77, 2, 87, 69, 11, 2, 69, 31, 20, 74, 80, 25, 29, 59, 11, 84, 33, 53, 88, 76, 41, 6, 17, 9, 73, 26, 61, 20];
    // println!("{:?}",v);
    //[8, 98, 77, 2, 87, 69, 11, 2, 69, 31, 20, 74, 80, 25, 29, 59, 11, 84, 33, 53, 88, 76, 41, 6, 17, 9, 73, 26, 61, 20]
    // Naive sort --> [2, 2, 6, 8, 9, 11, 11, 17, 20, 20, 25, 26, 29, 31, 33, 41, 53, 59, 61, 69, 69, 73, 74, 76, 77, 80, 84, 87, 88, 98] with 212 swaps
    // let c = naive_sort(&mut vec![1,2,3,4,5]);
    //Bubble sort  --> [2, 2, 6, 8, 9, 11, 11, 17, 20, 20, 25, 26, 29, 31, 33, 41, 53, 59, 61, 69, 69, 73, 74, 76, 77, 80, 84, 87, 88, 98] with 227 swaps
    // let c = bubble_sort(&mut vec![1,2,3,4,5]);
    // println!("Bubble sort early exit --> bubble_sort_early_exit {:?}",(&mut vec![1,2,3,4,5]));
    // let mut v = vec![2, 3, 1, 6, 5, 4];
    // selection_sort(&mut v);
    // println!("After selection sort v: {:?}",v);
    // insertion_sort(&mut v);
    // println!("After Insertion Sort : {:?}", v);
    // println!("After merge sort : {:?}",merge_sort::merge_sort_iterative(&mut v));
    // quicksort(&mut v);
    // println!("{:?}",v);
    // println!("After counting sort : {:?}",counting_sort(&mut v));
    let mut v = vec![329, 457, 657, 839, 436, 720, 355];
    println!("Before: {:?}", v);

    radix_sort(&mut v);

    println!("After : {:?}", v);
}
