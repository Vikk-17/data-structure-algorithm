pub struct ZeroMatrix;

impl ZeroMatrix {
    pub fn set_zeroes(matrix: &mut Vec<Vec<i32>>) {
        let rows = matrix.len();
        let cols = matrix[0].len();
        let mut zero_rows = vec![false; rows];
        let mut zero_cols = vec![false; cols];
        for row in 0..rows {
            for col in 0..cols {
                if matrix[row][col] == 0 {
                    zero_rows[row] = true;
                    zero_cols[col] = true;
                }
            }
        }

        for row in 0..rows {
            for col in 0..cols {
                if zero_rows[row] || zero_cols[col] {
                    matrix[row][col] = 0;
                }
            }
        }
    }
}


fn main() {
    let mut matrix = vec![vec![1, 1, 1], vec![1, 0, 1], vec![1, 1, 1]];
    ZeroMatrix::set_zeroes(&mut matrix);
    // [[1, 0, 1], [0, 0, 0], [1, 0, 1]]
    println!("Result: {:?}", matrix);
}
