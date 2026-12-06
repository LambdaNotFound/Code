//! LeetCode design problems: min stack

/**
 * 155. Min Stack
 *
 * MinStack() initializes the stack object.
 *     void push(int val) pushes the element val onto the stack.
 *     void pop() removes the element on the top of the stack.
 *     int top() gets the top element of the stack.
 *     int getMin() retrieves the minimum element in the stack.
 *
 * You must implement a solution with O(1) time complexity for each function.
 *
 * A second stack holds the minimums: push a value there when it is <= the
 * current minimum, and pop it when it leaves the main stack. The <= keeps one
 * copy per duplicate of the minimum, so popping one copy leaves the others.
 *
 * Time: O(1) for each operation
 * Space: O(n)
 * translated from go/dsa/design/min_stack.go
 */
#[derive(Default)]
pub struct MinStack {
    data: Vec<i32>, // elements stack
    mins: Vec<i32>, // minimums stack
}

impl MinStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, val: i32) {
        self.data.push(val);
        if self.mins.last().is_none_or(|&min| val <= min) {
            self.mins.push(val);
        }
    }

    pub fn pop(&mut self) {
        if self.data.pop() == self.mins.last().copied() {
            self.mins.pop();
        }
    }

    pub fn top(&self) -> i32 {
        self.data[self.data.len() - 1]
    }

    pub fn get_min(&self) -> i32 {
        self.mins[self.mins.len() - 1]
    }
}

/**
 * Tests: Go's cases from go/dsa/design/min_stack_test.go, plus edge cases.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_example() {
        let mut stack = MinStack::new();
        stack.push(-2);
        stack.push(0);
        stack.push(-3);
        assert_eq!(stack.get_min(), -3);
        stack.pop();
        assert_eq!(stack.top(), 0);
        assert_eq!(stack.get_min(), -2);
    }

    #[test]
    fn duplicate_minimum_survives_one_pop() {
        // with < instead of <=, the second 0 would not reach mins, and popping
        // it would drop the only 0 there
        let mut stack = MinStack::new();
        for val in [0, 1, 0] {
            stack.push(val);
        }
        stack.pop();
        assert_eq!(stack.get_min(), 0);
        stack.pop();
        assert_eq!(stack.get_min(), 0);
    }

    #[test]
    fn ascending_and_descending_pushes() {
        let mut stack = MinStack::new();
        for val in [1, 2, 3] {
            stack.push(val);
        }
        stack.pop();
        stack.pop();
        assert_eq!((stack.top(), stack.get_min()), (1, 1));

        let mut stack = MinStack::new();
        for val in [3, 2, 1] {
            stack.push(val);
        }
        assert_eq!(stack.get_min(), 1);
        stack.pop();
        assert_eq!(stack.get_min(), 2);
        stack.pop();
        assert_eq!(stack.get_min(), 3);
    }

    #[test]
    fn i32_limits() {
        let mut stack = MinStack::new();
        stack.push(i32::MAX);
        stack.push(i32::MIN);
        assert_eq!(stack.get_min(), i32::MIN);
        stack.pop();
        assert_eq!(stack.get_min(), i32::MAX);
    }

    #[test]
    fn matches_scan() {
        // as Test_MinStack_matchesScan: get_min against a scan of a plain Vec,
        // with a fixed linear congruential sequence standing in for Go's rand
        let mut seed: u64 = 155;
        let mut next = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let mut stack = MinStack::new();
        let mut model: Vec<i32> = Vec::new();
        for step in 0..2000 {
            if model.is_empty() || next(2) == 0 {
                let val = next(10) as i32 - 5;
                stack.push(val);
                model.push(val);
            } else {
                stack.pop();
                model.pop();
            }
            if let Some(&top) = model.last() {
                assert_eq!(stack.top(), top, "step {step}");
                assert_eq!(stack.get_min(), *model.iter().min().unwrap(), "step {step}");
            }
        }
    }
}
