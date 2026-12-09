pub struct Subsets;

impl Subsets {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut ans: Vec<Vec<i32>> = Vec::new();

        if nums.is_empty() {
            return vec![];
        }

        let n = nums.len();
        // total_iter = 2 ^ n;
        let total_iter = 1 << n;
        // iteration: 0 -> (2^n): 0 -> (1<<n)
        for num in 0..total_iter {
            let mut sub_list: Vec<i32> = Vec::new();
            // check for the set bit
            for i in 0..n {
                // check for the set bit;
                // if set take that number with index
                if (num & (1 << i)) != 0 {
                    sub_list.push(nums[i]);
                }
            }
            ans.push(sub_list);
        }
        ans
    }
}
