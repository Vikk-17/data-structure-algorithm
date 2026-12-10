use std::collections::HashMap;

pub struct StringSolution;

impl StringSolution {
    pub fn largest_odd_number(num: String) -> String {
        for (idx, ch) in num.char_indices().rev() {
            println!("Index: {} & Char: {}", idx, ch);
            if let Some(digit) = ch.to_digit(10) {
                println!("Digit: {digit}");
                if digit % 2 != 0 {
                    return num[..=idx].to_string();
                }
            }
        }
        "".to_string()
    }

    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }
        // use type or turbofish, otherwise:
        // type must be known at this point error
        let mut s_vec = s.chars().collect::<Vec<char>>();
        let mut t_vec = t.chars().collect::<Vec<char>>();

        // zero memory allocation, faster
        // O(1) auxilary space
        s_vec.sort_unstable();
        t_vec.sort_unstable();

        // s_vec.sort();
        // t_vec.sort();

        if s_vec != t_vec {
            return false;
        }
        true
    }

    pub fn rotate_and_find(s: String, goal: String) -> bool {
        // Index 0: [abcde]abcde  -> "abcde" (0 rotations)
        // Index 1: a[bcdea]bcde  -> "bcdea" (1 rotation)
        // Index 2: ab[cdeab]cde  -> "cdeab" (2 rotations)
        // Index 3: abc[deabc]de  -> "deabc" (3 rotations)
        // Index 4: abcd[eabcd]e  -> "eabcd" (4 rotations)
        //
        // if s.len() != goal.len() {
        //     return false;
        // }
        // let mut doubled = String::with_capacity(s.len() * 2);
        // doubled.push_str(&s);
        // doubled.push_str(&s);
        // if doubled.contains(&goal) {
        //     return true;
        // }
        // false

        return s.len() == goal.len() && (s.clone() + &s).contains(&goal);
    }

    pub fn frequency_sort(s: String) -> String {
        let mut freq_map = HashMap::new();
        let mut ans = String::with_capacity(s.len());

        for ch in s.chars() {
            *freq_map.entry(ch).or_insert(0) += 1;
        }
        // Frequency map: {'t': 1, 'e': 2, 'r': 1} 
        println!("Frequency map: {:?}", freq_map);

        let mut pairs: Vec<(char, usize)> = freq_map.into_iter().collect();
        // Pairs: [('t', 1), ('e', 2), ('r', 1)]
        println!("Pairs: {:?}", pairs);
        pairs.sort_unstable_by(|a, b| b.1.cmp(&a.1));
        // Pairs: [('e', 2), ('t', 1), ('r', 1)]
        println!("Pairs: {:?}", pairs);

        // Build the answer
        for (ch, count) in pairs {
            // push ch * count (0 -> count) times
            // a, 3 -> aaa
            for _ in 0..count {
                ans.push(ch);
            }
        }
        // Result: "eetr"
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::StringSolution;

    #[test]
    fn test_largest_even_odd_number() {
        let num: String = "52".to_string();
        let result = LargestOdd::largest_odd_number(num);
        assert_eq!(result, "5");
    }

    #[test]
    fn test_even_number() {
        let num: String = "4206".to_string();
        let result = LargestOdd::largest_odd_number(num);
        assert_eq!(result, "");
    }

    #[test]
    fn test_odd_number() {
        let num: String = "35427".to_string();
        let result = LargestOdd::largest_odd_number(num);
        assert_eq!(result, "35427");
    }
}
