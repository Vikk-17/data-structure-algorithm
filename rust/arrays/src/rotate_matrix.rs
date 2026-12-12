#![allow(dead_code)]

type Matrix = Vec<Vec<i32>>;
pub struct RotateMatrix;

impl RotateMatrix {
    /// Time Complexity: 0(N * N)
    /// Space Complexity: 0(N * N)
    pub fn rotate_brute_force(matrix: &Matrix) -> Matrix {
        let size = matrix.len();
        // Index out of bound if not allocated while accessing
        let mut ans: Matrix = vec![vec![0; size]; size];
        for i in 0..size {
            for j in 0..size {
                ans[j][(size - 1) - i] = matrix[i][j];
            }
        }
        ans
    }

    // Roatate Clockwise (90 degree)
    pub fn rotate(matrix: &mut Matrix) {
        RotateMatrix::tranpose(matrix);
        for row in matrix.iter_mut() {
            row.reverse();
        }
    }

    pub fn tranpose(matrix: &mut Matrix) {
        if matrix.is_empty() || matrix[0].is_empty() {
            return;
        }

        let n = matrix.len();
        for i in 0..n {
            for j in (i+1)..n {
                let (upper, lower) = matrix.split_at_mut(j);
                std::mem::swap(&mut upper[i][j], &mut lower[0][i]);
                // XOR to swap matrix[i][j] -> matrix[j][i]
                // matrix[i][j] ^= matrix[j][i];
                // matrix[j][i] ^= matrix[i][j];
                // matrix[i][j] ^= matrix[j][i];
            }
        }
    }
}

fn main() {
    let mut matrix: Matrix = vec![vec![5, 1, 9, 11], vec![2, 4, 8, 10], vec![13, 3, 6, 7], vec![15, 14, 12, 16]];
    // let result = RotateMatrix::rotate_brute_force(&mut matrix);
    RotateMatrix::rotate(&mut matrix);
    println!("Resultant Matrix: {:?}", matrix);

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotate_matrix_three_by_three_bf() {
        let mut matrix: Matrix = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        let result = RotateMatrix::rotate_brute_force(&mut matrix);
        assert_eq!(result, vec![[7,4,1],[8,5,2],[9,6,3]]);
    }

    #[test]
    fn test_rotate_matrix_four_by_four_bf() {
        let mut matrix: Matrix = vec![vec![5, 1, 9, 11], vec![2, 4, 8, 10], vec![13, 3, 6, 7], vec![15, 14, 12, 16]];
        let result = RotateMatrix::rotate_brute_force(&mut matrix);
        assert_eq!(result, vec![[15,13,2,5],[14,3,4,1],[12,6,8,9],[16,7,10,11]]);
    }
}
