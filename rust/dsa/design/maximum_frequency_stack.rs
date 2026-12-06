//! LeetCode design problems: maximum frequency stack

use std::collections::HashMap;

/**
 * 895. Maximum Frequency Stack
 *
 * Design a stack-like data structure to push elements to the stack and pop the most frequent element from the stack. Implement the FreqStack class:
 *
 * FreqStack() constructs an empty frequency stack.
 * void push(int val) pushes an integer val onto the top of the stack.
 * int pop() removes and returns the most frequent element in the stack. If there is a tie for the most frequent element, the element closest to the stack's top is removed and returned.
 *
 * One stack per frequency: a value pushed for the k-th time goes on stack k,
 * so pop takes the top of the highest non-empty stack. A value keeps its
 * copies on the lower stacks, which pop reaches once the highest one empties.
 * Those copies mean no stack below the highest is ever empty, so Go's map
 * from frequency to stack and its maxFreq become one Vec here, and maxFreq is
 * its length.
 *
 * Time: O(1) average for push and pop
 * Space: O(n)
 * translated from go/dsa/design/maximum_frequency_stack.go
 */
#[derive(Default)]
pub struct FreqStack {
    freq: HashMap<i32, usize>, // val → its current frequency
    group: Vec<Vec<i32>>,      // group[f - 1]: stack of the vals at frequency f
}

impl FreqStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, val: i32) {
        let freq = self.freq.entry(val).or_default();
        *freq += 1;
        if self.group.len() < *freq {
            self.group.push(Vec::new());
        }
        self.group[*freq - 1].push(val);
    }

    pub fn pop(&mut self) -> i32 {
        let stack = self.group.last_mut().expect("a non-empty stack");
        let top = stack.pop().expect("the highest stack is never empty");
        if stack.is_empty() {
            self.group.pop();
        }
        if let Some(freq) = self.freq.get_mut(&top) {
            *freq -= 1;
        }
        top
    }
}

/**
 * Tests: Go's cases from go/dsa/design/maximum_frequency_stack_test.go, plus
 * a check against a plain Vec.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_then_pop() {
        let cases: [(&[i32], &[i32]); 6] = [
            // same cases as Test_FreqStack in go/dsa/design/maximum_frequency_stack_test.go
            (&[5, 7, 5, 7, 4, 5], &[5, 7, 5, 4]), // LeetCode's example
            (&[42], &[42]),
            (&[1, 1, 1], &[1, 1, 1]),
            (&[1, 2], &[2, 1]), // tie broken by recency
            (&[1, 2, 1, 2, 3], &[2, 1, 3, 2, 1]),
            (
                &[1_000_000_000, 0, 1_000_000_000],
                &[1_000_000_000, 0, 1_000_000_000],
            ),
        ];
        for (pushes, pops) in cases {
            let mut fs = FreqStack::new();
            for &val in pushes {
                fs.push(val);
            }
            let got: Vec<i32> = pops.iter().map(|_| fs.pop()).collect();
            assert_eq!(got, pops, "{pushes:?}");
        }
    }

    #[test]
    fn push_after_pop_restores_frequency() {
        let mut fs = FreqStack::new();
        fs.push(1);
        fs.push(1);
        fs.pop();
        fs.push(2);
        fs.push(2);
        assert_eq!(fs.pop(), 2);
        assert_eq!(fs.pop(), 2); // tie at freq=1, 2 pushed more recently
    }

    #[test]
    fn matches_model() {
        // a plain Vec: pop the most frequent value, the one nearest the top on ties
        let mut seed: u64 = 895;
        let mut next = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let mut fs = FreqStack::new();
        let mut model: Vec<i32> = Vec::new();
        for step in 0..3000 {
            if model.is_empty() || next(3) != 0 {
                let val = next(6) as i32;
                fs.push(val);
                model.push(val);
            } else {
                let mut counts: HashMap<i32, usize> = HashMap::new();
                for &v in &model {
                    *counts.entry(v).or_default() += 1;
                }
                let top = counts.values().copied().max().unwrap_or(0);
                let at = model.iter().rposition(|v| counts[v] == top).unwrap_or(0);
                assert_eq!(fs.pop(), model.remove(at), "step {step}");
            }
        }
    }
}
