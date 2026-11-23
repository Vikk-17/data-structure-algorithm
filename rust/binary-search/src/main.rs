mod search;
// use search::{Search, Solution};

mod insert;
use insert::Insert;

// mod bound_search;
// use bound_search::BoundSearch;

fn main() {
    let arr: Vec<i32> = vec![1];
    let target = 1;

    let arr1: Vec<i32> = vec![1, 3, 5, 6];
    let target1 = 2;

    let idx = Insert::find_and_insert_index(arr1, target1);
    println!("{idx}");

    // let idx = BoundSearch::lower_bound_search(arr, target);
    // println!("{idx}");

    // let nums: Vec<i32> = vec![2, 3, 7, 10, 11, 11, 25];
    // let x = 11;
    // let idx1 = BoundSearch::upper_bound_search(nums, x);
    // println!("{idx1}");
}
