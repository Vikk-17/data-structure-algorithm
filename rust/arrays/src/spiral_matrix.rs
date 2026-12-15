#[allow(dead_code)]

pub struct SpiralMatrix;

impl SpiralMatrix {
    pub fn spiral_order(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        if matrix.is_empty() || matrix[0].is_empty() {
            return vec![];
        }
        let mut ans: Vec<i32> = Vec::new();
        let mut top = 0_isize;
        let mut left = 0_isize;
        // can go negative
        let mut right = matrix[0].len() as isize - 1;
        let mut bottom = matrix.len() as isize - 1;

        while bottom >= top && right >= left {
            // left -> right
            for i in left..=right {
                ans.push(matrix[top as usize][i as usize]);
            }
            top += 1;

            if right >= left {
                // top -> bottom
                for i in top..=bottom {
                    ans.push(matrix[i as usize][right as usize]);
                }
                right -= 1;
            }

            // right -> left
            if bottom >= top {
                for i in (left..=right).rev() {
                    ans.push(matrix[bottom as usize][i as usize]);
                }
                bottom -= 1;
            }

            // bottom -> top
            if right >= left {
                for i in (top..=bottom).rev() {
                    ans.push(matrix[i as usize][left as usize]);
                }
                left += 1;
            }
        }
        ans
    }
}

fn main() {
    // let matrix: Vec<Vec<i32>> = vec![vec![1, 2, 3, 4, 5, 6], vec![20, 21, 22, 23, 24, 7], vec![19, 32, 33, 34, 25, 8], vec![18, 31, 36, 35, 26, 9], vec![17, 30, 29, 28, 27, 10], vec![16, 15, 14, 13, 12, 11]];
    let matrix: Vec<Vec<i32>> = vec![vec![7], vec![9], vec![6]];
    let result: Vec<i32> = SpiralMatrix::spiral_order(matrix);
    println!("Result: {:?}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spiral_three_by_three() {
        let matrix: Vec<Vec<i32>> = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        let result = SpiralMatrix::spiral_order(matrix);
        assert_eq!(result, vec![1,2,3,6,9,8,7,4,5]);
    }

    #[test]
    fn test_spiral_four_by_three() {
        let matrix: Vec<Vec<i32>> = vec![vec![1, 2, 3, 4], vec![5, 6, 7, 8], vec![9, 10, 11, 12]];
        let result = SpiralMatrix::spiral_order(matrix);
        assert_eq!(result, vec![1,2,3,4,8,12,11,10,9,5,6,7]);
    }
}
