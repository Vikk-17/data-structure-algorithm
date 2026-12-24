pub struct Permutation;

impl Permutation {
    pub fn factorial(n: u64) -> u64 {
        (1..=n).product()
    }
    pub fn next_permutation(nums: &mut Vec<i32>) {
        if nums.is_empty() {
            return;
        }

        // total distint elements
        let n = nums.len();
        // k at a time
        let k = nums.len();

        // P(n) = n!/(n-k)! -> toatal iteration
        let iter = Self::factorial(n as u64) / Self::factorial((n-k) as u64);

        for i in 0..iter as usize {
            // take that particular element
            // and fix in the msb
            let element = nums[i as usize];
            let first = nums[0];
            // swap the element in between
            nums.swap(first as usize, element as usize);

            // loophole
            let remaining = &mut nums[i+1..];
            let remaining_length = remaining.len();

            for j in 1..remaining_length {
                remaining.swap(j-1, j);
            }
        }
    }
}

fn main() {
    let mut nums = vec![1, 2, 3];
    println!("Result: {:?}", Permutation::next_permutation(&mut nums));
}
