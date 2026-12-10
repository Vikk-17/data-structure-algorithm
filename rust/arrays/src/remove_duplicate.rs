// You are given an integer array nums sorted in non-decreasing order. Let k be the number of distinct elements in nums.
// Your task is to:
// Modify nums in-place so that its first k elements contain each distinct value exactly once, in sorted order.
// Return k.
// Only the first k elements of nums are checked. The remaining elements can have any value, and you do not need to change the length of the array.
// Custom Judge:
// The judge will test your solution with the following code:
// int[] nums = [...]; // Input array
// int[] expectedNums = [...]; // The expected answer with correct length
// int k = removeDuplicates(nums); // Calls your implementation
// assert k == expectedNums.length;
// for (int i = 0; i < k; i++) {
//     assert nums[i] == expectedNums[i];
// }
// If all assertions pass, then your solution will be accepted.
//
// Example 1:
// Input:
// let nums: Vec<i32> = vec![1, 1, 2];
// Output: 2, nums = [1,2,_]
// Explanation: Your function should return k = 2, with the first two elements of nums being 1 and 2 respectively.
// It does not matter what you leave beyond the returned k (hence they are underscores).
//
// Example 2:
// Input:
// let nums: Vec<i32> = vec![0, 0, 1, 1, 1, 2, 2, 3, 3, 4];
// Output: 5, nums = [0,1,2,3,4,_,_,_,_,_]
// Explanation: Your function should return k = 5, with the first five elements of nums being 0, 1, 2, 3, and 4 respectively.
// It does not matter what you leave beyond the returned k (hence they are underscores).
pub struct RemoveDuplicate;

impl RemoveDuplicate {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        let mut k = 1;
        for i in 1..nums.len() {
            if nums[i-1] != nums[i] {
                nums[k] = nums[i];
                k += 1;
            }
        }
        k as _
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_duplicate_three_elements(){
        let mut nums: Vec<i32> = vec![1, 1, 2];
        let result = RemoveDuplicate::remove_duplicates(&mut nums);
        assert_eq!(result, 2);
    }

    #[test]
    fn test_remove_duplicate_more_elements(){
        let mut nums: Vec<i32> = vec![0,0,1,1,1,2,2,3,3,4];
        let result = RemoveDuplicate::remove_duplicates(&mut nums);
        assert_eq!(result, 5);
    }
}
