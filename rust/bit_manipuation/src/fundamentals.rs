#![allow(dead_code)]
pub struct BitOperation;

impl BitOperation {
    /// Check for ith bit of n if set (non-zero)
    /// Return true if set otherwise false
    /// Process: n & (1 << i)
    pub fn check_set_bit(n: usize, i: usize) -> bool {
        let mask = 1 << i;
        if (n & mask) != 0 {
            return true;
        }
        false
    }

    pub fn count_set_bits(mut n: i32) -> i32 {
        // take mutable local copy of n by mut n
        // rust built-in method: n.count_ones()
        let mut count = 0;
        while n > 0 {
            // check the rightmost bit;
            if (n & 1) != 0 {
                count += 1;
            }
            // Shift n right by 1, it eventually reaches 0
            n >>= 1;
        }
        count
    }

    pub fn unset_right_most_bit(mut n: i32) -> i32 {
        n & (n-1)
    }

    /// Check for the last bit
    /// n & 1 == 0 -> even
    /// n & 1 == 1 -> odd
    pub fn check_even(n: usize) -> bool {
        if (n & 1) == 1 {
            // odd number
            return false;
        }
        true
    }

    /// Swap two numbers with bitwise xor
    /// a = 3, b = 4 -> a = 4, b = 3;
    pub fn swap(a: &mut usize, b: &mut usize) {
        *a ^= *b;
        *b ^= *a;
        *a ^= *b;
    }

    /// If a number is a power of two
    /// There will be only a single 1
    /// Check: n & (n-1)
    pub fn is_power_of_two(n: i32) -> bool {
        n > 0 && (n & (n-1) == 0)
    }

    /// Min bit flips to start -> goal
    /// start 10; goal 7
    /// Min bit flips: (start ^ goal) -> count total ones
    pub fn min_bit_flips(start: i32, goal: i32) -> i32 {
        // shadow the vars with mutatbility
        // let mut start = start;
        // let mut goal = goal;
        // // 10 -> 1010; 7 -> 0111; xor -> 1101 -> 13
        // let xor = start ^ goal;
        // println!("XOR: {xor}");
        // let mut one_count = 0;
        //
        // while goal > 0 {
        //     if (goal & 1) != 0 {
        //         one_count += 1;
        //         println!("One counts: {one_count}");
        //     }
        //     goal >>= 1;
        //     println!("start: {start}");
        // }
        // println!("One counts: {one_count}");
        // one_count

        (start ^ goal).count_ones() as i32
    }

    /// XOR of numbers in a Range L to R
    pub fn xor_number_range(l: i32, r: i32) -> i32 {
        let mut result = 0_i32;
        for i in l..=r {
            result ^= i;
        }
        result
    }

    /// Each element repeated twice except one
    /// Return the number that has occurance of 1
    pub fn single_number_twice(nums: Vec<i32>) -> i32 {
        // let mut result = 0_i32;
        // for num in nums.iter() {
        //     result ^= num;
        // }
        // result
        nums.iter().fold(0, |acc, &x| acc + x) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_bit_with_i() {
        let n = 10;
        let i = 1;

        let is_set = BitOperation::check_set_bit(n, i);
        assert_eq!(is_set, true);
    }

    #[test]
    fn test_0th_bit_for_set() {
        let n = 5;
        let i = 0;

        let is_set = BitOperation::check_set_bit(n, i);
        assert_eq!(is_set, true);
    }

    #[test]
    fn test_odd_number() {
        let n = 5;
        assert_eq!(BitOperation::check_even(n), false);
    }

    #[test]
    fn test_even_number() {
        let n = 6;
        assert_eq!(BitOperation::check_even(n), true);
    }

    #[test]
    fn test_swap() {
        let mut a = 3;
        let mut b = 4;
        BitOperation::swap(&mut a, &mut b);
        assert_eq!(a, 4);
        assert_eq!(b, 3);
    }

    #[test]
    fn test_is_power_of_two_one() {
        assert_eq!(BitOperation::is_power_of_two(1), true);
    }

    #[test]
    fn test_is_power_of_two_number() {
        assert_eq!(BitOperation::is_power_of_two(16), true);
    }

    #[test]
    fn test_is_power_of_two_odd_number() {
        assert_eq!(BitOperation::is_power_of_two(3), false);
    }
}
