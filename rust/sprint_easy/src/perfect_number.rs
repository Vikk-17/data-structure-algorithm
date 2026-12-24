pub struct PerfectNumber;

impl PerfectNumber {
    // pub fn check_perfect_number(num: i32) -> bool {
    //     if num <= 1 {
    //         return false;
    //     }
    //     let mut sum = 0;
    //     for i in 1..num {
    //         if num % i == 0 {
    //             sum += i;
    //         }
    //     }
    //     sum == num
    // }

    pub fn check_perfect_number(num: i32) -> bool {
        if num <= 1 {
            return false;
        }
        let mut sum = 1;
        for i in 2..=num.isqrt() {
            if num % i == 0 {
                if i * i == num {
                    sum += i;
                } else {
                    sum += i + (num / i);
                }
            }
        }
        sum == num
    }
}

fn main() {
    let num = 99999999;
    let result: bool = PerfectNumber::check_perfect_number(num);
    println!("Reult: {}", result);
}
