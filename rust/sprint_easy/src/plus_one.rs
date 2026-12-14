pub struct PlusOne;

impl PlusOne {
    pub fn plus_one(digits: Vec<i32>) -> Vec<i32> {
        let mut digits = digits;
        for i in (0..digits.len()).rev() {
            if digits[i] < 9 {
                digits[i] += 1;
                return digits;
            }

            digits[i] = 0;
        }

        digits.insert(0, 1);
        digits
    }
}

fn main() {
    let digits: Vec<i32> = vec![7,2,8,5,0,9,1,2,9,5,3,6,6,7,3,2,8,4,3,7,9,5,7,7,4,7,4,9,4,7,0,1,1,1,7,4,0,0,6];
    let result = PlusOne::plus_one(digits);
    println!("Result: {:?}", result);
}
