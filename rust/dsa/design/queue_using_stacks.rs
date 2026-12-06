//! LeetCode design problems: queue using stacks

/**
 * 232. Implement Queue using Stacks
 *
 * Push onto inbox. Pop and peek read outbox, refilling it from inbox only when
 * it is empty; the refill reverses inbox, so the oldest element ends on top.
 * peek can refill, so it takes &mut self where LeetCode's template has &self.
 *
 * Time: push, empty O(1); pop, peek O(1) amortized, since each element moves once
 * Space: O(n)
 * translated from go/dsa/design/queue_using_stacks.go
 */
#[derive(Default)]
pub struct MyQueue {
    inbox: Vec<i32>,  // push stack
    outbox: Vec<i32>, // pop stack
}

impl MyQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, x: i32) {
        self.inbox.push(x);
    }

    pub fn pop(&mut self) -> i32 {
        self.transfer();
        self.outbox.pop().expect("pop on an empty queue")
    }

    pub fn peek(&mut self) -> i32 {
        self.transfer();
        *self.outbox.last().expect("peek on an empty queue")
    }

    pub fn empty(&self) -> bool {
        self.inbox.is_empty() && self.outbox.is_empty()
    }

    // only when outbox is empty — preserving FIFO order
    fn transfer(&mut self) {
        if self.outbox.is_empty() {
            self.outbox.extend(self.inbox.drain(..).rev());
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/design/queue_using_stacks_test.go, plus a
 * check against VecDeque.
 */
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn my_queue() {
        // same cases as Test_MyQueue in go/dsa/design/queue_using_stacks_test.go
        assert!(MyQueue::new().empty());

        let mut q = MyQueue::new();
        q.push(1);
        assert!(!q.empty());

        let mut q = MyQueue::new();
        for x in [1, 2, 3] {
            q.push(x);
        }
        assert_eq!([q.pop(), q.pop(), q.pop()], [1, 2, 3]);
        assert!(q.empty());

        let mut q = MyQueue::new();
        q.push(10);
        q.push(20);
        assert_eq!(q.peek(), 10);
        assert_eq!(q.peek(), 10);
        assert_eq!(q.pop(), 10);

        let mut q = MyQueue::new(); // interleaved
        q.push(1);
        q.push(2);
        assert_eq!(q.pop(), 1);
        q.push(3);
        assert_eq!(q.pop(), 2);
        assert_eq!(q.pop(), 3);
        assert!(q.empty());
    }

    #[test]
    fn leetcode_example() {
        let mut q = MyQueue::new();
        q.push(1);
        q.push(2);
        assert_eq!(q.peek(), 1);
        assert_eq!(q.pop(), 1);
        assert!(!q.empty());
    }

    #[test]
    fn matches_vec_deque() {
        let mut q = MyQueue::new();
        let mut model = VecDeque::new();
        for step in 0..2000 {
            match step * 7 % 3 {
                _ if model.is_empty() => {
                    q.push(step);
                    model.push_back(step);
                }
                0 => {
                    q.push(step);
                    model.push_back(step);
                }
                1 => assert_eq!(Some(q.pop()), model.pop_front(), "step {step}"),
                _ => assert_eq!(Some(q.peek()), model.front().copied(), "step {step}"),
            }
            assert_eq!(q.empty(), model.is_empty());
        }
    }
}
