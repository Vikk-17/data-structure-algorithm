// Given an integer array nums and an integer target, return the first index at which target occurs.
// Return -1 when target is not present in the array.
// Example 1
// Input: nums = [10, 20, 30, 40, 50], target = 30
// Output: 2
// Explanation: The target element 30 is present at index 2, so the answer is 2.
//
// Example 2
// Input: nums = [5, 8, 12, 16], target = 10
// Output: -1
// Explanation: The target element 10 is not present in the array, so the answer is -1.

pub struct LinearSearch;

impl LinearSearch {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        if nums.is_empty() {
            return -1;
        }
        let size = nums.len();
        for i in 0..size-1 {
            if nums[i] == target {
                return i as i32;
            }
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_return() {
        let nums: Vec<i32> = vec![10, 20, 30, 40, 50];
        let target = 30;
        let result =  LinearSearch::search(nums, target);
        assert_eq!(result, 2);
    }

    #[test]
    fn negative_return() {
        let nums: Vec<i32> = vec![5, 8, 12, 16, 50];
        let target = 10;
        let result =  LinearSearch::search(nums, target);
        assert_eq!(result, -1);
    }
}
