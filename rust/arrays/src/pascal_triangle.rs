pub struct PascalTriangle;

impl PascalTriangle {

    pub fn factorial(n: u128) -> u128 {
        (1..=n).product()
    }

    // Naive approach: Expensive calculation
    pub fn generate_factorial(num_rows: i32) -> Vec<Vec<i32>> {
        let mut ans: Vec<Vec<i32>> = Vec::new();

        for i in 0..num_rows {
            let mut sub_list: Vec<i32> = Vec::new();

            for j in 0..i+1 {
                let num = Self::factorial(i as u128) / (Self::factorial(j as u128) * Self::factorial((i-j) as u128));
                sub_list.push(num as i32);
            }
            ans.push(sub_list);
        }
        ans
    }

    pub fn generate(num_rows: i32) -> Vec<Vec<i32>> {
        let mut ans: Vec<Vec<i32>> = Vec::new();
        for i in 0..num_rows {
            let mut row = vec![1; (i+1) as usize];
            for j in 1..i as usize {
                // C(n, k) = C(n-1, k-1) + C(n-1, k);
                row[j] = ans[i as usize - 1][j-1] + ans[i as usize - 1][j];
            }
            ans.push(row);
        }
        ans
    }

    pub fn get_row(row_index: i32) -> Vec<i32> {
        let mut ans: Vec<Vec<i32>> = Vec::new();

        for i in 0..=row_index as usize {
            // total 4 elements
            let mut row = vec![1; (i+1) as usize];

            for j in 1..i as usize {
                row[j] = ans[i as usize - 1][j-1] + ans[i as usize - 1][j];
            }
            ans.push(row);
        }
        ans[row_index as usize].clone()
    }
}

fn main() {
    let num_rows: i32 = 3;
    // let result = PascalTriangle::factorial(num_rows as u128);
    // let result = PascalTriangle::generate(num_rows);

    let result = PascalTriangle::get_row(num_rows);
    println!("PascalTriangle: {:?}", result);
}
