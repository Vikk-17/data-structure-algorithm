// Problem Statement
// Given a non-empty integer array nums, return its largest element.
// Example 1
// Input: nums = [2, 5, 1, 9, 3]
// Output: 9
//
// Explanation: Among all elements, 9 is the greatest value.
// Example 2
// Input: nums = [-4, -1, -9, -2]
// Output: -1
//
// Explanation: Among all negative numbers, -1 is the greatest value.

pub struct LargestElement;

impl LargestElement {
    pub fn largest_element(nums: Vec<i32>) -> i32 {
        if nums.is_empty() {
            return -1;
        }
        let size: usize = nums.len();
        let mut max = nums[0];
        for i in 0..size-1 {
            if nums[i] >= max {
                max = nums[i];
            }
        }
        max
    }

    pub fn largest_element(nums: Vec<i32>) -> i32 {
        if nums.is_empty() || nums.len() < 2{
            return -1;
        }

        let mut max = i32::MAX;
        let second_max = i32::MAX;

        for i in 0..nums.len()-1 {
            if nums[i] >= max {
                second_max = max;
                max = nums[i];
            } else if nums[i] > second_max && nums[i] == largest {
                second_max = nums[i];
            }
        }
        second_max
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_test() {
        let nums: Vec<i32> = vec![2, 5, 1, 9, 3];
        assert_eq!(LargestElement::largest_element(nums), 9);
    }

    #[test]
    fn negative_test() {
        let nums: Vec<i32> = vec![-4, -1, -9, -2];
        assert_eq!(LargestElement::largest_element(nums), -1);
    }
}
