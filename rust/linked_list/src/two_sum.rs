// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
  pub val: i32,
  pub next: Option<Box<ListNode>>
}

impl ListNode {
  #[inline]
  fn new(val: i32) -> Self {
    ListNode {
      next: None,
      val
    }
  }
}

pub struct Solution;
impl Solution {
    pub fn add_two_numbers(l1: Option<Box<ListNode>>, l2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut head = Box::new(ListNode::new(0));
        let mut current = &mut head;
        let mut carry = 0;
        // shadow the vars as mutable
        let mut l1 = l1;
        let mut l2 = l2;
        // carry > 0;
        // if sum = 10;
        // then should be [0] -> [1]
        while l1.is_some() || l2.is_some() || carry > 0 {
            let mut sum = 0;
            if let Some(node) = l1 {
                // add the l1.val to the sum
                // sum = 2
                sum += node.val;
                // move l1 to next node
                l1 = node.next;
            }
            if let Some(node) = l2 {
                // add the l2.val to the sum
                // sum = 5
                sum += node.val;
                // move l1 to next node
                l2 = node.next;
            }
            // if sum > 10; normalize it & add to carry
            carry = sum / 10;
            // create a new node with remainder
            // 4 + 6 -> 0; node with 0 and put 1 into carry
            current.next = Some(Box::new(ListNode::new(sum%10)));
            current = current.next.as_mut().unwrap();
        }
        head.next
    }
}

// function to convert vector into ListNode
fn to_list(nums: &[i32]) -> Option<Box<ListNode>> {
    let mut head = None;
    for &val in nums.iter().rev() {
        let mut node = Box::new(ListNode::new(val));
        node.next = head;
        head = Some(node);
    }
    head
}

fn main() {
    // let l1: ListNode = ListNode {2 s}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_two_numbers() {
        let l1 = to_list(&[1, 2, 3]);
        let l2 = to_list(&[4, 5, 6]);
        let result = Solution::add_two_numbers(l1, l2);
        assert_eq!(result, to_list(&[5, 7, 9]));
    }
}
