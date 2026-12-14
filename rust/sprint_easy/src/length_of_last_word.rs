pub struct LastWord;

impl LastWord {
    pub fn length_of_last_word(s: String) -> i32 {
        let s: Vec<&str> = s.trim().split_whitespace().collect();
        s[s.len() - 1].chars().count() as i32
    }

    pub fn str_str(haystack: String, needle: String) -> i32 {
        if haystack.contains(&needle) {
            return haystack.find(&needle).unwrap() as i32;
        }
        -1
    }

    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        if nums.is_empty() {
            return -1;
        }

        let mut left = 0;
        let mut right = nums.len();

        // binary search for the element
        while left < right {
            let mid = left + (right - left) / 2;

            if target == nums[mid] {
                return mid as i32;
            } else if target < nums[mid] {
                // becaus right is exclusive now, we dont need to substract
                // or else subtract overflow
                right = mid;
            } else {
                left = mid + 1;
            }
        }

        left as i32
    }

    pub fn largest_common_prefix(strs: Vec<String>) -> String {
        let mut strs = strs;
        strs.sort_unstable();
        println!("Strings: {:?}", strs);
        let first = strs.first().unwrap();
        let last = strs.last().unwrap();
        first.chars().zip(last.chars())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a)
            .collect()
    }

    /// The algorithm for myAtoi(string s) is as follows:
    /// Whitespace: Ignore any leading whitespace (" ").
    /// Signedness: Determine the sign by checking if the next character is '-' or '+', assuming positivity if neither present.
    /// Conversion: Read the integer by skipping leading zeros until a non-digit character is encountered or the end of the string is reached. If no digits were read, then the result is 0.
    /// Rounding: If the integer is out of the 32-bit signed integer range [-231, 231 - 1], then round the integer to remain in the range. Specifically, integers less than -231 should be rounded to -231, and integers greater than 231 - 1 should be rounded to 231 - 1.
    /// Return the integer as the final result.
    pub fn my_atoi(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mut i = 0;
        let mut sign: i64 = 1;
        let mut result: i64 = 0;
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            if bytes[i] == b'-' {
                sign = -1;
            }
            i+=1;
        }
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            result = result * 10 + (bytes[i] - b'0') as i64;
            let signed = result * sign;
            if signed > i32::MAX as i64 {
                return i32::MAX;
            }
            if signed < i32::MIN as i64 {
                return i32::MIN;
            }
            i += 1;
        }
        (result * sign) as i32
    }

    pub fn reverse_words(s: String) -> String {
        let s_reverse: Vec<&str> = s.trim().split_whitespace().rev().collect();
        println!("S reverse: {:?}", s_reverse.join(" "));
        "".to_string()
    }
}


fn main() {
    // let s = "hello world".to_string();
    // let nums: Vec<i32> = vec![1, 3, 5, 6];
    // let target: i32 = 0;
    // let strs: Vec<String> = vec!["flower".to_string(), "flow".to_string(), "flight".to_string()];
    // let strs: Vec<String> = vec!["dog".to_string(), "racecar".to_string(), "car".to_string()];
    let s = "hello world".to_string();
    let result = LastWord::reverse_words(s);
    println!("Result: {}", result);
}
