//! LeetCode backtracking problem: next greater numerically balanced number

pub struct Solution;

impl Solution {
    /**
     * 2048. Next Greater Numerically Balanced Number
     *
     * An integer x is numerically balanced if every digit d in it occurs exactly
     * d times. Return the smallest numerically balanced number strictly greater
     * than n, for 0 <= n <= 10^6.
     *
     * Input: n = 1000
     * Output: 1333
     *
     * Backtracking
     *     1224444 is balanced, so the answer has at most 7 digits, and only the
     *     digits 1-7 can appear in it. Build numbers digit by digit, using digit
     *     d at most d times. owed counts the digits the number still needs: for
     *     each digit d in use, d minus its count. A number is balanced when owed
     *     is 0, and a prefix whose owed no longer fits in 7 digits is cut. That
     *     cut takes the search from 656,082 calls down to 787.
     *     Collect the 278 balanced numbers, sort them, and binary search for the
     *     first one above n.
     *
     * Time: O(1), a fixed 787 calls and 278 numbers whatever n is
     * Space: O(1), for the same reason
     * translated from go/dsa/backtracking/next_beautiful_number.go
     */
    pub fn next_beautiful_number(n: i32) -> i32 {
        const MAX_DIGITS: usize = 7;

        // count[d]: copies of digit d used so far
        fn generate(
            num: i32,
            length: usize,
            owed: usize,
            count: &mut [usize; MAX_DIGITS + 1],
            nums: &mut Vec<i32>,
        ) {
            if num > 0 && owed == 0 {
                nums.push(num);
            }
            for d in 1..=MAX_DIGITS {
                if count[d] == d {
                    continue;
                }
                let next_owed = if count[d] == 0 {
                    owed + d - 1
                } else {
                    owed - 1
                };
                if length + 1 + next_owed > MAX_DIGITS {
                    continue; // the digits still owed no longer fit
                }
                count[d] += 1;
                generate(num * 10 + d as i32, length + 1, next_owed, count, nums);
                count[d] -= 1;
            }
        }

        let mut nums = Vec::new();
        generate(0, 0, 0, &mut [0; MAX_DIGITS + 1], &mut nums);
        nums.sort_unstable();
        nums[nums.partition_point(|&x| x <= n)]
    }

    // next_beautiful_number_naive tests each number above n in turn. The answer
    // is at most 1224444, so it tries at most about 560,000 numbers (n = 666666).
    // Time: O((answer - n) × digits)
    // Space: O(1)
    pub fn next_beautiful_number_naive(n: i32) -> i32 {
        fn is_balanced(mut x: i32) -> bool {
            let mut count = [0; 10];
            while x > 0 {
                count[(x % 10) as usize] += 1;
                x /= 10;
            }
            count.iter().enumerate().all(|(d, &c)| c == 0 || c == d)
        }
        (n + 1..).find(|&x| is_balanced(x)).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Next = fn(i32) -> i32;

    const VERSIONS: [(&str, Next); 2] = [
        ("backtracking", Solution::next_beautiful_number),
        ("naive", Solution::next_beautiful_number_naive),
    ];

    /// Every balanced number up to limit, found by counting the digits of each
    /// number's decimal string, independently of both solutions.
    fn balanced_up_to(limit: i32) -> Vec<i32> {
        (1..=limit)
            .filter(|x| {
                let s = x.to_string();
                s.bytes()
                    .all(|b| s.bytes().filter(|&c| c == b).count() == (b - b'0') as usize)
            })
            .collect()
    }

    #[test]
    fn next_beautiful_number() {
        let cases = [
            ("example 1: 1 is balanced but not greater", 1, 22),
            ("example 2", 1000, 1333),
            ("example 3: 3111 has three 1s", 3000, 3133),
            ("smallest n", 0, 1),
            ("just below a balanced number", 1332, 1333),
            ("balanced n: 2222 has four 2s", 1333, 3133),
            ("after the last 4-digit permutation of 1333", 3331, 4444),
            ("13333 has four 3s", 13000, 14444),
            ("just below 666666", 666665, 666666),
            ("widest gap: largest 6-digit one", 666666, 1224444),
            ("largest n", 1000000, 1224444),
        ];
        for (version, next) in VERSIONS {
            for (name, n, expected) in cases {
                assert_eq!(next(n), expected, "{version}: {name}");
            }
        }
    }

    #[test]
    fn next_beautiful_number_matches_counting() {
        let balanced = balanced_up_to(1224444);
        assert_eq!(balanced.len(), 110); // 1224444 is the 110th
        let want = |n: i32| balanced[balanced.partition_point(|&b| b <= n)];

        // n just below and at every balanced number in range, then random n
        let mut ns: Vec<i32> = balanced
            .iter()
            .filter(|&&b| b <= 1_000_000)
            .flat_map(|&b| [b - 1, b])
            .collect();
        let mut state: u64 = 2048;
        for _ in 0..200 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ns.push(((state >> 33) % 1_000_001) as i32);
        }

        for (version, next) in VERSIONS {
            for &n in &ns {
                assert_eq!(next(n), want(n), "{version}: n={n}");
            }
        }
    }
}
