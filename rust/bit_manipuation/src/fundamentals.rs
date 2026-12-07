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
        // take mutaable local copy of n by mut n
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
