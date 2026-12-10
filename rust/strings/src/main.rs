#![allow(dead_code)]
mod largest_odd;
use largest_odd::StringSolution;
fn reverse_string(s: &mut Vec<char>) {
    s.reverse()
}

fn is_palindrome(s: String) -> bool {
    // let shadow the var
    let mut original = s.clone();
    println!("Original String: {:?}", original);
    original = original
        .to_lowercase()
        .chars()
        .filter(|x| x.is_alphanumeric())
        .collect();
    println!("Original String: {:?}", original);
    let reversed: String = original.chars().rev().collect();
    println!("Reversed String: {:?}", reversed);
    if original == reversed {
        return true;
    }
    false
}


fn main() {
    // Reverse of a string
    // let mut s: Vec<char> = vec!['h', 'e', 'l', 'l', 'o'];
    // reverse_string(&mut s);
    // println!("Reverse: {:?}", s);

    // check if is_palindrome
    // let s: String = "A man, a plan, a canal: Panama".to_string();
    // let is_palindrome = is_palindrome(s);
    // println!("Result: {}", is_palindrome);
    // let num: String = "35427".to_string();
    // let result = StringSolution::largest_odd_number(num);
    // println!("{:?}", result);


    // check for anagram
    // let s: String = "anagram".to_string();
    // let t: String = "nagaram".to_string();
    //
    // let result = StringSolution::is_anagram(s, t);


    // rotation of string
    // let s: String = "abcde".to_string();
    // let goal: String = "cdeab".to_string();
    // let result = StringSolution::rotate_string(s, goal);
    // println!("Result: {:?}", result);

    // sort chars by freq
    let s: String = "tree".to_string();
    let result = StringSolution::frequency_sort(s);
    println!("Result: {:?}", result);
}
