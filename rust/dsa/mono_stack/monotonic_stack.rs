//! LeetCode monotonic stack problems: trapping rain water, largest rectangle
//! in a histogram, daily temperatures, remove duplicate letters
//!
//! Monotonic stack template:
//!
//! ```text
//! for item in items {
//!     while let Some(&top) = stack.last() && top <> item {
//!         stack.pop();
//!         processing
//!     }
//!     stack.push(item);
//! }
//! ```

pub struct Solution;

impl Solution {
    /**
     * 42. Trapping Rain Water <- Monotonic Descending Stack
     *
     * Keep a stack of indices whose heights decrease from bottom to top. A bar
     * taller than the top pops it: the popped bar is the bottom of a pool
     * whose walls are the new top (left) and the current bar (right), so the
     * pool adds (min(left, right) - bottom) × (the gap between the walls).
     * With no left wall left, nothing is trapped. The total is at most
     * 2·10⁴ bars × 10⁵ high, under i32::MAX.
     *
     * Time: O(n), each index pushed and popped once
     * Space: O(n) for the stack
     * translated from go/dsa/mono_stack/monotonic_stack.go
     */
    pub fn trap(height: Vec<i32>) -> i32 {
        let mut water = 0;
        let mut stack: Vec<usize> = Vec::new(); // heights decreasing from bottom to top
        for (i, &right) in height.iter().enumerate() {
            while let Some(&bottom) = stack.last()
                && height[bottom] < right
            {
                stack.pop();
                let Some(&left) = stack.last() else {
                    break; // no left wall
                };
                water += (height[left].min(right) - height[bottom]) * (i - left - 1) as i32;
            }
            stack.push(i);
        }
        water
    }

    /**
     * 84. Largest Rectangle in Histogram <- Monotonic Ascending Stack
     *
     * Keep a stack of indices whose heights increase from bottom to top. A
     * lower bar pops every taller one: the popped bar's rectangle spans from
     * just after the new top to just before the current bar, since everything
     * in between is at least as tall. chain adds a last bar of height 0 that
     * flushes the stack without copying heights.
     *
     * Time: O(n), each index pushed and popped once
     * Space: O(n) for the stack
     * translated from go/dsa/mono_stack/monotonic_stack.go
     */
    pub fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
        let mut best = 0;
        let mut stack: Vec<usize> = Vec::with_capacity(heights.len() + 1);
        for (i, h) in heights.iter().copied().chain([0]).enumerate() {
            while let Some(&top) = stack.last()
                && heights[top] > h
            {
                stack.pop();
                // an empty stack reaches index 0
                let width = stack.last().map_or(i, |&left| i - left - 1);
                best = best.max(heights[top] * width as i32);
            }
            stack.push(i);
        }
        best
    }

    /**
     * 739. Daily Temperatures
     *
     * days to wait until next *warmer* day
     * Input: temperatures = [73,74,75,71,69,72,76,73]
     * Output: [1,1,4,2,1,1,0,0]
     *
     * Keep a stack of the days still waiting, their temperatures
     * non-increasing from bottom to top. A warmer day pops every cooler day on
     * top and answers it; days left on the stack at the end keep their 0.
     *
     * Time: O(n), each day pushed and popped once
     * Space: O(n) for the stack
     * translated from go/dsa/mono_stack/monotonic_stack.go
     */
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut waits = vec![0; temperatures.len()];
        let mut stack: Vec<usize> = Vec::new(); // days still waiting
        for (i, &temp) in temperatures.iter().enumerate() {
            while let Some(&j) = stack.last()
                && temperatures[j] < temp
            {
                stack.pop();
                waits[j] = (i - j) as i32;
            }
            stack.push(i);
        }
        waits
    }

    // daily_temperatures_right_to_left walks from the last day back, keeping a
    // stack of the days ahead that can still be someone's next warmer day.
    // Before answering day i it pops every day no warmer than i, which i hides
    // from all the days before it; the top is then i's answer, and an empty
    // stack leaves the 0.
    // Time: O(n)
    // Space: O(n) for the stack
    pub fn daily_temperatures_right_to_left(temperatures: Vec<i32>) -> Vec<i32> {
        let mut waits = vec![0; temperatures.len()];
        let mut stack: Vec<usize> = Vec::new();
        for i in (0..temperatures.len()).rev() {
            while stack
                .last()
                .is_some_and(|&j| temperatures[j] <= temperatures[i])
            {
                stack.pop();
            }
            if let Some(&j) = stack.last() {
                waits[i] = (j - i) as i32;
            }
            stack.push(i);
        }
        waits
    }

    /**
     * 316. Remove Duplicate Letters
     *
     * Return the lexicographically smallest subsequence of s that holds each
     * distinct letter exactly once.
     * Input: s = "cbacdcbc"
     * Output: "acdb"
     *
     * Build the answer on a stack, left to right, skipping letters already on
     * it. Before pushing a letter, pop every larger letter on top that appears
     * again later: taking its later copy instead puts the smaller letter
     * first. A letter at its last occurrence stays, whatever comes after. s
     * holds only lowercase letters, so it is walked as bytes with arrays of 26.
     *
     * Time: O(n)
     * Space: O(1) besides the output: 26 letters at most on the stack
     * translated from go/dsa/mono_stack/monotonic_stack.go
     */
    pub fn remove_duplicate_letters(s: String) -> String {
        let s = s.as_bytes();
        let mut last_index = [0; 26];
        for (i, &c) in s.iter().enumerate() {
            last_index[(c - b'a') as usize] = i;
        }

        let mut stack: Vec<u8> = Vec::with_capacity(26);
        let mut in_stack = [false; 26];
        for (i, &c) in s.iter().enumerate() {
            if in_stack[(c - b'a') as usize] {
                continue;
            }
            while let Some(&top) = stack.last()
                && top > c
                && last_index[(top - b'a') as usize] > i
            {
                in_stack[(top - b'a') as usize] = false;
                stack.pop();
            }
            in_stack[(c - b'a') as usize] = true;
            stack.push(c);
        }
        stack.into_iter().map(char::from).collect()
    }
}

/**
 * Tests: Go's cases from go/dsa/mono_stack/monotonic_stack_test.go, every
 * problem against brute force on random inputs, and runs at LeetCode's sizes.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Daily = fn(Vec<i32>) -> Vec<i32>;
    const DAILY_METHODS: [(&str, Daily); 2] = [
        ("daily_temperatures", Solution::daily_temperatures),
        (
            "daily_temperatures_right_to_left",
            Solution::daily_temperatures_right_to_left,
        ),
    ];

    fn rng(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    fn random_ints(next: &mut impl FnMut(u64) -> u64, n: u64, lo: i32, hi: i32) -> Vec<i32> {
        (0..n)
            .map(|_| lo + next((hi - lo + 1) as u64) as i32)
            .collect()
    }

    #[test]
    fn trap() {
        // same cases as Test_trap in go/dsa/mono_stack/monotonic_stack_test.go
        let cases: [(&[i32], i32); 7] = [
            (&[0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1], 6),
            (&[4, 2, 0, 3, 2, 5], 9),
            (&[0, 0, 0], 0),
            (&[1, 2, 3], 0),
            (&[3, 3, 3], 0),
            (&[5], 0),
            (&[5, 0, 5], 5),
        ];
        for (height, want) in cases {
            assert_eq!(Solution::trap(height.to_vec()), want, "{height:?}");
        }
    }

    /// Each bar fills to the lower of the tallest walls on its two sides.
    fn water_by_walls(height: &[i32]) -> i32 {
        let left_max: Vec<i32> = height
            .iter()
            .scan(0, |m, &h| {
                *m = (*m).max(h);
                Some(*m)
            })
            .collect();
        let mut right_max: Vec<i32> = height
            .iter()
            .rev()
            .scan(0, |m, &h| {
                *m = (*m).max(h);
                Some(*m)
            })
            .collect();
        right_max.reverse();
        (0..height.len())
            .map(|i| left_max[i].min(right_max[i]) - height[i])
            .sum()
    }

    #[test]
    fn trap_matches_walls() {
        let mut next = rng(42);
        for _ in 0..500 {
            let n = 1 + next(20);
            let height = random_ints(&mut next, n, 0, 5);
            assert_eq!(
                Solution::trap(height.clone()),
                water_by_walls(&height),
                "{height:?}"
            );
        }
        let height = random_ints(&mut next, 20_000, 0, 100_000); // LeetCode's limits
        assert_eq!(Solution::trap(height.clone()), water_by_walls(&height));
    }

    #[test]
    fn largest_rectangle_area() {
        // same cases as Test_largestRectangleArea in go/dsa/mono_stack/monotonic_stack_test.go
        let cases: [(&[i32], i32); 8] = [
            (&[2, 1, 5, 6, 2, 3], 10),
            (&[2, 4], 4),
            (&[7], 7),
            (&[0], 0),
            (&[1, 2, 3, 4, 5], 9),
            (&[5, 4, 3, 2, 1], 9),
            (&[3, 3, 3], 9),
            (&[4, 0, 4], 4),
        ];
        for (heights, want) in cases {
            assert_eq!(
                Solution::largest_rectangle_area(heights.to_vec()),
                want,
                "{heights:?}"
            );
        }
    }

    /// Every span [i, j], with the span's lowest bar as the rectangle's height.
    fn rectangle_by_pairs(heights: &[i32]) -> i32 {
        let mut best = 0;
        for i in 0..heights.len() {
            let mut low = heights[i];
            for (j, &h) in heights.iter().enumerate().skip(i) {
                low = low.min(h);
                best = best.max(low * (j - i + 1) as i32);
            }
        }
        best
    }

    #[test]
    fn largest_rectangle_area_matches_pairs() {
        let mut next = rng(84);
        for _ in 0..500 {
            let n = 1 + next(20);
            let heights = random_ints(&mut next, n, 0, 6);
            assert_eq!(
                Solution::largest_rectangle_area(heights.clone()),
                rectangle_by_pairs(&heights),
                "{heights:?}"
            );
        }
    }

    #[test]
    fn largest_rectangle_area_largest_inputs() {
        // LeetCode's limits: 10⁵ bars of height at most 10⁴
        assert_eq!(
            Solution::largest_rectangle_area(vec![10_000; 100_000]),
            1_000_000_000
        );
        let rising: Vec<i32> = (1..=10_000).collect(); // bar i spans to the end
        let want = rising.iter().map(|&h| h * (10_001 - h)).max().unwrap();
        assert_eq!(Solution::largest_rectangle_area(rising), want);
    }

    #[test]
    fn daily_temperatures() {
        // same cases as Test_dailyTemperatures in go/dsa/mono_stack/monotonic_stack_test.go
        let cases: [(&[i32], &[i32]); 7] = [
            (&[73, 74, 75, 71, 69, 72, 76, 73], &[1, 1, 4, 2, 1, 1, 0, 0]),
            (&[30, 40, 50, 60], &[1, 1, 1, 0]),
            (&[30, 60, 90], &[1, 1, 0]),
            (&[70, 70, 70], &[0, 0, 0]),
            (&[90, 80, 70], &[0, 0, 0]),
            (&[42], &[0]),
            (&[50, 40, 60], &[2, 1, 0]),
        ];
        for (name, daily) in DAILY_METHODS {
            for (temperatures, want) in cases {
                assert_eq!(
                    daily(temperatures.to_vec()),
                    want,
                    "{name}: {temperatures:?}"
                );
            }
        }
    }

    /// Looks ahead from each day for the first warmer one.
    fn waits_by_scanning(temperatures: &[i32]) -> Vec<i32> {
        temperatures
            .iter()
            .enumerate()
            .map(|(i, &temp)| {
                temperatures[i + 1..]
                    .iter()
                    .position(|&t| t > temp)
                    .map_or(0, |gap| gap as i32 + 1)
            })
            .collect()
    }

    #[test]
    fn daily_temperatures_matches_scanning() {
        let mut next = rng(739);
        let mut cases: Vec<Vec<i32>> = Vec::new();
        for _ in 0..500 {
            let n = 1 + next(20);
            cases.push(random_ints(&mut next, n, 30, 35)); // ties are common
        }
        cases.push(random_ints(&mut next, 100_000, 30, 100)); // LeetCode's limits
        for temperatures in &cases {
            let want = waits_by_scanning(temperatures);
            for (name, daily) in DAILY_METHODS {
                assert!(
                    daily(temperatures.clone()) == want,
                    "{name}: {temperatures:?}"
                );
            }
        }
        for (name, daily) in DAILY_METHODS {
            assert_eq!(daily(vec![70; 100_000]), vec![0; 100_000], "{name}");
        }
    }

    #[test]
    fn remove_duplicate_letters() {
        // same cases as Test_removeDuplicateLetters in go/dsa/mono_stack/monotonic_stack_test.go
        let cases = [
            ("bcabc", "abc"),
            ("cbacdcbc", "acdb"),
            ("a", "a"),
            ("aaaa", "a"),
            ("abc", "abc"),
            ("dcba", "dcba"),
            ("abacb", "abc"),
        ];
        for (s, want) in cases {
            assert_eq!(
                Solution::remove_duplicate_letters(s.to_string()),
                want,
                "{s}"
            );
        }
    }

    /// The smallest subsequence holding each distinct letter of s exactly once.
    fn smallest_by_subsets(s: &[u8]) -> String {
        let distinct = s.iter().fold(0u32, |bits, &c| bits | 1 << (c - b'a'));
        (1u32..1 << s.len())
            .filter_map(|mask| {
                let picked: Vec<u8> = (0..s.len())
                    .filter(|i| mask >> i & 1 == 1)
                    .map(|i| s[i])
                    .collect();
                let bits = picked.iter().fold(0u32, |bits, &c| bits | 1 << (c - b'a'));
                (bits == distinct && picked.len() == distinct.count_ones() as usize)
                    .then_some(picked)
            })
            .min()
            .map(|picked| String::from_utf8(picked).unwrap())
            .unwrap()
    }

    #[test]
    fn remove_duplicate_letters_matches_subsets() {
        let mut next = rng(316);
        for _ in 0..300 {
            let s: Vec<u8> = (0..1 + next(10)).map(|_| b'a' + next(4) as u8).collect();
            let text = String::from_utf8(s.clone()).unwrap();
            assert_eq!(
                Solution::remove_duplicate_letters(text.clone()),
                smallest_by_subsets(&s),
                "{text}"
            );
        }
    }

    #[test]
    fn remove_duplicate_letters_largest_inputs() {
        // LeetCode's 10⁴ letters. The alphabet's first copy is already the
        // answer; with the alphabet reversed, a comes from one copy, b from a
        // later one, and so on, which 26 or more copies allow
        let alphabet = "abcdefghijklmnopqrstuvwxyz";
        let reversed: String = alphabet.chars().rev().collect();
        assert_eq!(
            Solution::remove_duplicate_letters(alphabet.repeat(384)),
            alphabet
        );
        assert_eq!(
            Solution::remove_duplicate_letters(reversed.repeat(384)),
            alphabet
        );
    }
}
