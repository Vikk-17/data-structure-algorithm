use std::collections::HashSet;

pub struct Intersection;

impl Intersection {
    /// Brute force approach
    /// Time Complexity: 0(N * M)
    /// Space Complexity: 0(R)
    pub fn intersection_brute_force(nums1: &Vec<i32>, nums2: &Vec<i32>) -> Vec<i32> {
        let mut result: Vec<i32> = Vec::new();
        let size1 = nums1.len();
        let size2 = nums2.len();
        // return if both the array is empty
        if nums1.is_empty() && nums2.is_empty() {
            return vec![];
        }
        for i in  0..size1 {
            let current = nums1[i];
            for j in 0..size2 {
                if current == nums2[j] && !result.contains(&current){
                    result.push(current);
                }
            }
        }
        result
    }

    pub fn intersection_better(nums1: &[i32], nums2: &[i32]) -> HashSet<i32> {
        let mut set: HashSet<i32> = nums1.iter().copied().collect();
        nums2.iter()
            .filter(|x| set.contains(x))
            .copied()
            .collect()
    }

}


#[cfg(test)]
mod tests {
    use std::vec;

use super::*;

    #[test]
    fn test_intersection_success() {
        let nums1 = vec![1, 2, 2, 4];
        let nums2 = vec![2, 2, 4, 6];
        let result = Intersection::intersection_brute_force(&nums1, &nums2);
        assert_eq!(result, Vec::from([2, 4]));
    }
    #[test]
    fn test_intersection_empty_result() {
        let nums1 = vec![1, 3, 5];
        let nums2 = vec![2, 4, 6];
        let result = Intersection::intersection_better(&nums1, &nums2);
        assert_eq!(result, HashSet::from([]));
    }

}
