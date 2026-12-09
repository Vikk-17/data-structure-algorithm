pub struct DivideNumbers;

impl DivideNumbers {
    /// 1. Get the max number less than dividend
    /// 2. Deduct the number from dividend
    /// 3. Keep the 2's power and add to result
    pub fn divide(dividend: i32, divisor: i32) -> i32 {
        // if both are same return 1
        if divisor == dividend {
            return 1;
        }
        // take the absolute value
        // positive
        let mut sign = true;
        // handle the negative case
        // if each of one is negative then set sign to false (negative)
        // divisor != 0; constraint
        if (dividend >= 0 && divisor < 0) || (dividend < 0 && divisor > 0) {
            sign = false;
        }

        // Typecast to i64 or else would get overflow for i32::min value (2147483648)
        // (i32::min).abs() does not fit into i32: 2147483647 (last)
        let mut nume = (dividend as i64).abs();
        let deno = (divisor as i64).abs();
        let mut quotient = 0;

        // run this until dividend is smaller
        while nume >= deno {
            let mut count = 0;
            while nume >= (deno << (count + 1)) {
                count += 1;
            }
            // condition to reduce dividend
            quotient += 1 << count;
            nume -= deno << count;
        }

        if sign {
            quotient.min(i32::MAX as i64) as i32
        } else {
            (-quotient).max(i32::MIN as i64) as i32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_positive_division() {
        let divisor = 3;
        let dividend = 10;
        let result = DivideNumbers::divide(dividend, divisor);
        assert_eq!(result, 3);
    }

    #[test]
    fn test_negative_division() {
        let divisor = -3;
        let dividend = 7;
        let result = DivideNumbers::divide(dividend, divisor);
        assert_eq!(result, -2);
    }

    #[test]
    fn test_edge_division() {
        let dividend = -2147483648;
        let divisor = -1;

        let result = DivideNumbers::divide(dividend, divisor);
        assert_eq!(result, 2147483647);
    }
}
