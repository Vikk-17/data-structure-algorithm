pub struct ThreeSum;

impl ThreeSum {
    pub fn three_sum_bf(nums: Vec<i32>) -> Vec<Vec<i32>> {
        if nums.len() < 3 {
            return vec![];
        }
        let size = nums.len();
        let mut list = Vec::new();
        for i in 0..size-2 {
            for j in i+1..size-1 {
                for k in j+1..size {
                    let num = nums[i] + nums[j] + nums[k];
                    let is_sum = num == 0;
                    let mut inner_list = Vec::new();
                    if i!=j && i!=k && j!=k && is_sum {
                        inner_list.push(nums[i]);
                        inner_list.push(nums[j]);
                        inner_list.push(nums[k]);
                        inner_list.sort();

                        list.push(inner_list);
                    }
                }
            }
        }
        list
    }

    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let size = nums.len();
        if size < 3 {
            return vec![];
        }
        let mut nums = nums;
        nums.sort_unstable();
        let mut ans: Vec<Vec<i32>> = Vec::new();
        for i in 0..size {
            if i > 0 && nums[i] == nums[i-1] {
                continue;
            }
            let mut j = i + 1;
            let mut k = size - 1;

            while j < k {
                let sum = nums[i] + nums[j] + nums[k];
                if sum < 0 {
                    j += 1;
                }
                else if sum > 0 {
                    k -= 1;
                }
                else {
                    ans.extend_from_slice(&[vec![nums[i], nums[j], nums[k]]]);
                    j += 1;
                    k -= 1;
                    while j < k && nums[j] == nums[j-1] {
                        j += 1;
                    }
                    while j < k && nums[k] == nums[k+1] {
                        k -= 1;
                    }
                }
            }
        }
        ans
    }

    pub fn four_sum(nums: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        let size = nums.len();
        if size < 4 {
            return vec![];
        }
        let mut nums = nums;
        nums.sort_unstable();
        let mut ans: Vec<Vec<i32>> = Vec::new();

        for i in 0..size-3 {
            if i > 0 && nums[i] == nums[i-1] { continue; }
            for j in i+1..size-2 {
                if j != i + 1 && nums[j] == nums[j-1] { continue; }
                let mut k = j + 1;
                let mut l = size - 1;

                while k < l {
                    let sum = nums[i] as i64
                        + nums[j] as i64
                        + nums[k] as i64
                        + nums[l] as i64;
                    if sum == target as i64 {
                        ans.extend_from_slice(&[vec![nums[i], nums[j], nums[k], nums[l]]]);
                        k += 1;
                        l -= 1;
                        while k < l && nums[k] == nums[k-1] { k += 1; }
                        while k < l && nums[l] == nums[l+1] { l -= 1; }
                    }
                    else if sum > target as i64 { l -= 1; }
                    else { k += 1; }
                }
            }

        }
        ans
    }
}

fn main() {
    let nums: Vec<i32> = vec![1000000000,1000000000,1000000000,1000000000];
    let result = ThreeSum::four_sum(nums, -294967296);
    println!("Result: {:?}", result);
}
