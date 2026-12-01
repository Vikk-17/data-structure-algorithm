// Given an integer array nums and an integer k, rotate the array by k positions to the left.
// Example 1
// Input: nums = [1, 2, 3, 4, 5], k = 2
// Output: [3, 4, 5, 1, 2]
// Explanation: After rotating left by 2 places, 1 and 2 move to the end, and the remaining elements shift left.
//
// Example 2
// Input: nums = [10, 20, 30, 40, 50, 60], k = 3
// Output: [40, 50, 60, 10, 20, 30]
// Explanation: After rotating left by 3 places, 10, 20, and 30 move to the end.

pub struct LeftRotateArray;
pub struct RightRotateArray;

impl LeftRotateArray {
    // Time Complexit: O(N * K)
    // Space Complexity: O(1); no extra space other than temp vars
    pub fn brute_force(nums: &mut Vec<i32>, k: i32) {
        let size = nums.len();
        // if the size is less than  1 return immediately
        if size <= 1 || k == 0 {
            return;
        }
        // normalize the k
        // k is not mutable/either use diff vars or same k
        // to prevent naming conflict used diff vars
        let k = k % size as i32;
        // k times rotation
        for _ in 0..k {
            let first = nums[0];
            // shift elements
            // 2 -> 1; 1 -> 0
            for j in 1..size {
                nums [j-1] = nums[j];
            }
            nums[size - 1] = first;
        }
    }

    // #[cfg(any())]
    pub fn optimal(nums: &mut Vec<i32>, k: i32) {
        // Optimal approach
        // reverse the first k element
        // reverse the remaining elements
        // reverse the entire array
        // TC: 0(N) + O(N-K) + O(K) -> O(2N) -> O(N)
        // SC: 0(1)
        println!("Array: {:?}", nums);
        let size = nums.len();

        if  size <= 1 || k == 0 {
            return;
        }
        let k = k % size as i32;
        nums[0..k as usize].reverse();
        nums[k as usize..size-1].reverse();
        nums.reverse();
        println!("Entire reversed array: {:?}", nums);
    }
}

impl RightRotateArray {
    pub fn optimal(nums: &mut Vec<i32>, k: i32) {
        // Optimal approach
        // reverse the first k element
        // reverse the remaining elements
        // reverse the entire array
        // TC: 0(N) + O(N-K) + O(K) -> O(2N) -> O(N)
        // SC: 0(1)
        println!("Array: {:?}", nums);
        let size = nums.len();

        if  size <= 1 || k == 0 {
            return;
        }
        let k = k % size as i32;
        let mid = size.saturating_sub(k as usize);
        nums[0..mid].reverse();
        nums[mid..size].reverse();
        nums.reverse();
        println!("Entire reversed array: {:?}", nums);
    }
}

fn main() {
    // let mut nums = vec![1, 2, 3, 4, 5, 6, 7];
    let k = 3;
    // LeftRotateArray::optimal(&mut nums, k);

    let mut nums1 = vec![1, 2];
    RightRotateArray::optimal(&mut nums1, k);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brute_force_success() {
        let mut nums: Vec<i32> = vec![1, 2, 3, 4, 5];
        let k = 2;
        LeftRotateArray::brute_force(&mut nums, k);
        assert_eq!(nums, vec![3, 4, 5, 1, 2]);
    }

    #[test]
    fn brute_force_three_rotation() {
        let mut nums: Vec<i32> = vec![1, 2, 3, 4, 5, 6, 7];
        let k = 3;
        LeftRotateArray::brute_force(&mut nums, k);
        assert_eq!(nums, vec![4, 5, 6, 7,  1, 2, 3]);
    }

    #[test]
    fn brute_force_zero_element() {
        let mut nums: Vec<i32> = vec![];
        let k = 3;
        LeftRotateArray::brute_force(&mut nums, k);
        assert_eq!(nums, vec![]);
    }

    #[test]
    fn brute_force_zero_rotation() {
        let mut nums: Vec<i32> = vec![1, 2, 3, 4, 5, 6, 7];
        let k = 0;
        LeftRotateArray::brute_force(&mut nums, k);
        assert_eq!(nums, vec![1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn optimal_right_rotate_large_k() {
        let mut nums: Vec<i32> = vec![1, 2];
        let k = 3;
        RightRotateArray::optimal(&mut nums, k);
        assert_eq!(nums, vec![2, 1]);
    }
}
