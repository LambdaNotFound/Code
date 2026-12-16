//! Monotonic stack: indices whose values stay sorted, so when a new element
//! pops an index, the new element is that index's next greater (or smaller)
//! and the element below it is its previous one. Each index is pushed and
//! popped once: O(n).
//!
//! A `Vec` is the stack; `while let Some(&top) = stack.last()` with a
//! `break` reads the top without holding a borrow across the pop. Lines
//! marked SLOT change from problem to problem.

/// Index of the next strictly greater element to the right. 739, 496, 503, 901.
pub fn next_greater(nums: &[i32]) -> Vec<Option<usize>> {
    let mut next = vec![None; nums.len()];
    let mut stack: Vec<usize> = Vec::new(); // values non-increasing
    for (i, &x) in nums.iter().enumerate() {
        while let Some(&top) = stack.last() {
            if nums[top] >= x {
                break; // SLOT: <= for next smaller
            }
            next[top] = Some(i);
            stack.pop();
        }
        stack.push(i);
    }
    next
}

/// Largest rectangle in a histogram; a 0 bar at the end flushes. 84, 85, 1793.
pub fn largest_rectangle(heights: &[i32]) -> i32 {
    let mut best = 0;
    let mut stack: Vec<usize> = Vec::new(); // heights increasing
    for i in 0..=heights.len() {
        let h = heights.get(i).copied().unwrap_or(0);
        while let Some(&top) = stack.last() {
            if heights[top] < h {
                break;
            }
            stack.pop();
            let width = match stack.last() {
                Some(&left) => i - left - 1,
                None => i,
            };
            best = best.max(heights[top] * width as i32); // SLOT: contribution
        }
        stack.push(i);
    }
    best
}

/// Rain water between bars, filled one layer per pop. 42.
pub fn trap(height: &[i32]) -> i32 {
    let mut water = 0;
    let mut stack: Vec<usize> = Vec::new(); // heights decreasing
    for (i, &h) in height.iter().enumerate() {
        while let Some(&bottom) = stack.last() {
            if height[bottom] >= h {
                break;
            }
            stack.pop();
            let Some(&left) = stack.last() else {
                break; // no left wall
            };
            water += (height[left].min(h) - height[bottom]) * (i - left - 1) as i32;
        }
        stack.push(i);
    }
    water
}

/// Smallest subsequence holding each letter once; greedy stack. 316, 1081, 402.
pub fn remove_duplicate_letters(s: &str) -> String {
    let s = s.as_bytes();
    let mut last = [0; 26];
    for (i, &c) in s.iter().enumerate() {
        last[(c - b'a') as usize] = i;
    }
    let mut in_stack = [false; 26];
    let mut stack: Vec<u8> = Vec::with_capacity(26);
    for (i, &c) in s.iter().enumerate() {
        if in_stack[(c - b'a') as usize] {
            continue;
        }
        while let Some(&top) = stack.last() {
            if top < c || last[(top - b'a') as usize] < i {
                break; // SLOT: when popping is allowed
            }
            in_stack[(top - b'a') as usize] = false;
            stack.pop();
        }
        stack.push(c);
        in_stack[(c - b'a') as usize] = true;
    }
    String::from_utf8(stack).expect("input is lowercase ASCII")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_greater_and_daily_temperatures() {
        let temps = [73, 74, 75, 71, 69, 72, 76, 73];
        let next = next_greater(&temps);
        let n = None;
        assert_eq!(
            next,
            [Some(1), Some(2), Some(6), Some(5), Some(5), Some(6), n, n]
        );
        let wait: Vec<usize> = next
            .iter()
            .enumerate()
            .map(|(i, j)| j.map_or(0, |j| j - i))
            .collect();
        assert_eq!(wait, [1, 1, 4, 2, 1, 1, 0, 0]);
    }

    #[test]
    fn histogram_and_water() {
        assert_eq!(largest_rectangle(&[2, 1, 5, 6, 2, 3]), 10);
        assert_eq!(largest_rectangle(&[2, 4]), 4);
        assert_eq!(trap(&[0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]), 6);
        assert_eq!(trap(&[4, 2, 0, 3, 2, 5]), 9);
    }

    #[test]
    fn greedy_letters() {
        assert_eq!(remove_duplicate_letters("bcabc"), "abc");
        assert_eq!(remove_duplicate_letters("cbacdcbc"), "acdb");
    }
}
