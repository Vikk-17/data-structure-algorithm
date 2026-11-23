pub struct Insert;

impl Insert {
    pub fn find_and_insert_index(nums: Vec<i32>, target: i32) -> i32 {
        // if the number is exist; return that number
        if nums.is_empty() {
            return -1;
        }

        let mut low = 0;
        let mut high = nums.len() - 1;
        // if no lower bound exists return this value
        let mut result = nums.len();

        while low <= high {
            let mut mid = low + (high - low) / 2;
            // if nums[mid] == target {
            //     return mid as i32;
            // }
            if mid != 0 && nums[mid] >= target {
                result = mid;
                high = mid - 1;
                // return mid as i32;
            } else {
                low = mid + 1;
            }
        }
        result as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array1() {
        let arr: Vec<i32> = vec![1, 3, 5, 6];
        let target = 2;
        let result = Insert::find_and_insert_index(arr, target);
        assert_eq!(result, 1);
    }

    // This test case is failing
    #[test]
    fn test_single_element() {
        let arr: Vec<i32> = vec![1];
        let target = 1;
        let result = Insert::find_and_insert_index(arr, target);
        assert_eq!(result, 0);
    }
}


