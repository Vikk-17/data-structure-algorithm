pub struct LargestSum;

impl LargestSum {
    // kadane's algorithm
    pub fn max_sum_array(nums: Vec<i32>) -> i32 {
        let mut sum = 0;
        let mut maxi = i32::MIN;
        let n = nums.len();

        for i in 0..n {
            sum += nums[i];
            if sum > maxi {
                maxi = sum;
            }
            if sum < 0 {
                sum = 0;
            }
        }
        maxi
    }
}

fn main() {
    let nums: Vec<i32> = vec![-2, 1, -3, 4, -1, 2, 1, -5, 4];
    let result = LargestSum::max_sum_array(nums);
    println!("Max sum: {result}");
}
