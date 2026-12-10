#![allow(dead_code)]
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
    let s: String = "A man, a plan, a canal: Panama".to_string();
    let is_palindrome = is_palindrome(s);
    println!("Result: {}", is_palindrome);
}
