pub struct Prime;

impl Prime {
    pub fn count_primes(num: i32) -> i32 {
        // has to be strictly less than the number
        // reject if it is less than 2
        if num <= 2 {
            return 0;
        }
        let n = num as usize;
        // false -> composite / potential prime
        // potential primes and 
        let mut not_prime = vec![false; n];
        let mut count = 0;
        for i in 2..n {
            // check if the composite is already marked
            if !not_prime[i] {
                count += 1;
                let mut j = 2;
                while i * j < n {
                    not_prime[i * j] = true;
                    j += 1;
                }
            }
        }
        count
    }
}

fn main() {
    let num = 10;
    let result = Prime::count_primes(num);
    println!("Result: {:?}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_primes() {
        assert_eq!(Prime::count_primes(10), 4);
    }
}
