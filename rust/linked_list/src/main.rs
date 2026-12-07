mod two_sum;

use std::mem;
type Link = Option<Box<Node>>;

struct List {
    head: Link,
}

struct Node {
    val: i32,
    next: Link,
}

impl List {
    fn new() -> Self {
        List { head: None }
    }

    fn push(&mut self, val: i32) {
        // we don't know the size at compile time
        let new_node = Box::new(Node {
            val,
            // src: None, dest: head
            next: mem::replace(&mut self.head, None),
        });
        // now the head points to the new node
        self.head = Some(new_node);
    }

    fn pop(&mut self) -> Option<i32> {
        match mem::replace(&mut self.head, None) {
            None => None,
            Some(node) => {
                self.head = node.next;
                Some(node.val)
            }
        }
    }
}

// still need to understand/decode this drop method/impl
impl Drop for List {
    fn drop(&mut self) {
        let mut cur_link = mem::replace(&mut self.head, None);
        while let Some(mut boxed_node) = cur_link {
            cur_link = mem::replace(&mut boxed_node.next, None);
        }
    }
}

fn main() {
    println!("Hello, world!");
}
