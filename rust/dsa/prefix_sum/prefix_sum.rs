//! LeetCode prefix sum problems: product of array except self, contiguous
//! array, subarray sum equals k, binary subarrays with sum, continuous
//! subarray sum

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /**
     * 238. Product of Array Except Self
     *
     * answer[i] is the product of everything left of i times everything
     * right of i, so build both and multiply, with no division.
     *
     * [a, b, c, d]
     *
     * LEFT  [1      a     ab     abc]    prefix
     * RIGHT [bcd    cd    d       1 ]    suffix
     * ANS   [bcd    acd   abd    abc]
     *
     * LeetCode promises every prefix and suffix product fits in i32.
     *
     * Time: O(n)
     * Space: O(n) for the two product arrays
     * translated from go/dsa/prefix_sum/prefix_sum.go
     */
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut prefix = vec![1; n];
        let mut suffix = vec![1; n];
        for i in 1..n {
            prefix[i] = prefix[i - 1] * nums[i - 1];
        }
        for i in (0..n - 1).rev() {
            suffix[i] = suffix[i + 1] * nums[i + 1];
        }
        prefix.iter().zip(&suffix).map(|(p, s)| p * s).collect()
    }

    // Follow-up, O(1) extra space (the output doesn't count): build the left
    // products in the answer itself, then sweep from the right, multiplying
    // each entry by a running product of the suffix.
    // Time: O(n)
    // Space: O(1) besides the output
    pub fn product_except_self_constant_space(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut answer = vec![1; n];
        for i in 1..n {
            answer[i] = answer[i - 1] * nums[i - 1];
        }
        let mut right = 1; // product of nums[i+1..]
        for i in (0..n).rev() {
            answer[i] *= right;
            right *= nums[i];
        }
        answer
    }

    /**
     * 525. Contiguous Array
     *
     * Count a 0 as -1 and a 1 as +1: a subarray with as many 0s as 1s then
     * sums to 0, so it lies between two equal prefix sums. Keep the first
     * index of each prefix sum; a repeat at i closes a subarray of length
     * i - first. entry().or_insert(i) stores i only the first time and
     * returns the first index after that.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/prefix_sum/prefix_sum.go
     */
    pub fn find_max_length(nums: Vec<i32>) -> i32 {
        // first_seen[prefix_sum] = earliest index where this prefix sum occurred
        let mut first_seen = HashMap::from([(0, -1)]); // sum 0 seen before index 0
        let (mut prefix_sum, mut max_len) = (0, 0);
        for (i, num) in (0..).zip(nums) {
            prefix_sum += if num == 0 { -1 } else { 1 }; // transform: 0 → -1, 1 → +1
            let first = *first_seen.entry(prefix_sum).or_insert(i);
            max_len = max_len.max(i - first);
        }
        max_len
    }

    // The same first-seen map over an explicit prefix array, prefix[i] the sum
    // of nums[..i], so index 0 holds the empty prefix in place of the -1 base
    // case.
    // Time: O(n)
    // Space: O(n)
    pub fn find_max_length_alt(nums: Vec<i32>) -> i32 {
        let mut prefix = vec![0; nums.len() + 1];
        for (i, &num) in nums.iter().enumerate() {
            prefix[i + 1] = prefix[i] + if num == 0 { -1 } else { 1 };
        }
        let mut first_seen = HashMap::new();
        (0..)
            .zip(prefix)
            .map(|(i, sum)| i - *first_seen.entry(sum).or_insert(i))
            .max()
            .unwrap_or(0)
    }

    /**
     * 560. Subarray Sum Equals K
     *
     * nums[i..j] sums to k when prefix_sum[j] - prefix_sum[i] == k. Values can
     * be negative, so a sliding window can't decide when to shrink; instead
     * each prefix sum counts the earlier prefix sums equal to prefix_sum - k.
     * Sums stay within 2*10^4 * 1000 and counts within n(n+1)/2, so i32 holds
     * both.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/prefix_sum/prefix_sum.go
     */
    pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
        // prefix_sum_freq[sum] = how many prefixes seen so far have this sum
        let mut prefix_sum_freq = HashMap::from([(0, 1)]); // base case: empty prefix
        let (mut prefix_sum, mut count) = (0, 0);
        for num in nums {
            prefix_sum += num;
            // each earlier prefix with sum prefix_sum - k starts a subarray
            // that ends here
            count += prefix_sum_freq.get(&(prefix_sum - k)).unwrap_or(&0);
            *prefix_sum_freq.entry(prefix_sum).or_insert(0) += 1;
        }
        count
    }

    // Brute force: build the prefix sums, then check every pair (i, j).
    // Time: O(n²)
    // Space: O(n)
    pub fn subarray_sum_naive(nums: Vec<i32>, k: i32) -> i32 {
        let mut prefix_sum = vec![0; nums.len() + 1];
        for (i, &num) in nums.iter().enumerate() {
            prefix_sum[i + 1] = prefix_sum[i] + num;
        }
        let pairs = prefix_sum.iter().enumerate().map(|(i, &earlier)| {
            prefix_sum[i + 1..]
                .iter()
                .filter(|&&later| later - earlier == k)
                .count()
        });
        pairs.sum::<usize>() as i32
    }

    /**
     * 930. Binary Subarrays With Sum
     *
     * Count subarrays ending at j with sum == goal:
     * [0, ..., i]            prefixSum[i]
     * [0, ..., ..., j]       prefixSum[j]
     *            delta       the subarray's sum
     * prefixSum[j] - prefixSum[i] == goal, so look up prefixSum[j] - goal.
     * Add prefixSum[j] to the map AFTER the lookup: before it, goal == 0
     * would also count the empty subarray.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/prefix_sum/prefix_sum.go
     */
    pub fn num_subarrays_with_sum(nums: Vec<i32>, goal: i32) -> i32 {
        let mut count_map = HashMap::from([(0, 1)]);
        let (mut prefix_sum, mut count) = (0, 0);
        for num in nums {
            prefix_sum += num;
            count += count_map.get(&(prefix_sum - goal)).unwrap_or(&0);
            *count_map.entry(prefix_sum).or_insert(0) += 1;
        }
        count
    }

    // Brute force: every pair of prefix sums.
    // Time: O(n²)
    // Space: O(n)
    pub fn num_subarrays_with_sum_naive(nums: Vec<i32>, goal: i32) -> i32 {
        let mut prefix_sum = vec![0; nums.len() + 1];
        for (i, &num) in nums.iter().enumerate() {
            prefix_sum[i + 1] = prefix_sum[i] + num;
        }
        let pairs = prefix_sum.iter().enumerate().map(|(start, &earlier)| {
            prefix_sum[start + 1..]
                .iter()
                .filter(|&&later| later - earlier == goal)
                .count()
        });
        pairs.sum::<usize>() as i32
    }

    /**
     * 523. Continuous Subarray Sum
     *
     * its length is at least two, and the sum of the elements of the subarray
     * is a multiple of k.
     *
     * Math: (a - b) % k == 0  ↔  a % k == b % k
     *
     * Sums reach 10^5 * 10^9, so keep only the running remainder, in i64:
     * a remainder below k ≤ 2^31-1 plus a value up to 10^9 can pass i32.
     *
     * Time: O(n)
     * Space: O(min(n, k)), one entry per remainder seen
     * translated from go/dsa/prefix_sum/prefix_sum.go
     */
    pub fn check_subarray_sum(nums: Vec<i32>, k: i32) -> bool {
        // remainder -> earliest index where this remainder was seen
        let mut remainder_to_index = HashMap::from([(0, -1)]);
        let mut remainder = 0;
        for (i, num) in (0..).zip(nums) {
            remainder = (remainder + i64::from(num)) % i64::from(k);
            let first = *remainder_to_index.entry(remainder).or_insert(i);
            if i - first >= 2 {
                // nums[first+1 ..= i] has length i - first
                return true;
            }
        }
        false
    }

    // Brute force: every pair of prefix sums at least two apart.
    // Time: O(n²)
    // Space: O(n)
    pub fn check_subarray_sum_naive(nums: Vec<i32>, k: i32) -> bool {
        let mut prefix_sum = vec![0; nums.len() + 1];
        for (i, &num) in nums.iter().enumerate() {
            prefix_sum[i + 1] = prefix_sum[i] + i64::from(num);
        }
        let k = i64::from(k);
        prefix_sum.iter().enumerate().any(|(i, &earlier)| {
            prefix_sum
                .iter()
                .skip(i + 2)
                .any(|&later| (later - earlier) % k == 0)
        })
    }
}

/**
 * Tests: Go's cases from go/dsa/prefix_sum/prefix_sum_test.go, each problem
 * against a brute force that sums or multiplies every subarray directly, and
 * LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::*;

    /// xorshift64, so the tests need no crate for randomness
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// a value in lo..=hi
        fn between(&mut self, lo: i32, hi: i32) -> i32 {
            lo + self.below((hi - lo + 1) as u64) as i32
        }

        fn vec(&mut self, n: usize, lo: i32, hi: i32) -> Vec<i32> {
            (0..n).map(|_| self.between(lo, hi)).collect()
        }
    }

    type Product = fn(Vec<i32>) -> Vec<i32>;
    type Length = fn(Vec<i32>) -> i32;
    type Count = fn(Vec<i32>, i32) -> i32;
    type Check = fn(Vec<i32>, i32) -> bool;

    const PRODUCTS: [(&str, Product); 2] = [
        ("product_except_self", Solution::product_except_self),
        (
            "product_except_self_constant_space",
            Solution::product_except_self_constant_space,
        ),
    ];
    const LENGTHS: [(&str, Length); 2] = [
        ("find_max_length", Solution::find_max_length),
        ("find_max_length_alt", Solution::find_max_length_alt),
    ];
    const SUBARRAY_SUMS: [(&str, Count); 2] = [
        ("subarray_sum", Solution::subarray_sum),
        ("subarray_sum_naive", Solution::subarray_sum_naive),
    ];
    const BINARY_SUMS: [(&str, Count); 2] = [
        ("num_subarrays_with_sum", Solution::num_subarrays_with_sum),
        (
            "num_subarrays_with_sum_naive",
            Solution::num_subarrays_with_sum_naive,
        ),
    ];
    const CHECKS: [(&str, Check); 2] = [
        ("check_subarray_sum", Solution::check_subarray_sum),
        (
            "check_subarray_sum_naive",
            Solution::check_subarray_sum_naive,
        ),
    ];

    fn product_brute(nums: &[i32]) -> Vec<i32> {
        (0..nums.len())
            .map(|i| {
                let others = nums.iter().enumerate().filter(|&(j, _)| j != i);
                others.map(|(_, &num)| num).product()
            })
            .collect()
    }

    fn max_length_brute(nums: &[i32]) -> i32 {
        let mut best = 0;
        for i in 0..nums.len() {
            let (mut zeros, mut ones) = (0, 0);
            for (j, &num) in nums.iter().enumerate().skip(i) {
                if num == 0 {
                    zeros += 1;
                } else {
                    ones += 1;
                }
                if zeros == ones {
                    best = best.max(j - i + 1);
                }
            }
        }
        best as i32
    }

    /// The subarrays that sum to k, for 560 and 930.
    fn subarrays_summing_to(nums: &[i32], k: i32) -> i32 {
        let mut count = 0;
        for i in 0..nums.len() {
            let mut sum = 0;
            for &num in &nums[i..] {
                sum += num;
                if sum == k {
                    count += 1;
                }
            }
        }
        count
    }

    fn check_brute(nums: &[i32], k: i32) -> bool {
        (0..nums.len()).any(|i| {
            let mut sum = i64::from(nums[i]);
            nums[i + 1..].iter().any(|&num| {
                sum += i64::from(num);
                sum % i64::from(k) == 0
            })
        })
    }

    #[test]
    fn product_except_self() {
        let cases = [
            (vec![1, 2, 3, 4], vec![24, 12, 8, 6]),
            (vec![-1, 1, 0, -3, 3], vec![0, 0, 9, 0, 0]),
            (vec![5], vec![1]),
            (vec![2, 3], vec![3, 2]),
            (vec![0, 0, 1], vec![0, 0, 0]),
            (vec![-2, -3, -4], vec![12, 8, 6]),
        ];
        for (name, f) in PRODUCTS {
            for (nums, want) in &cases {
                assert_eq!(f(nums.clone()), *want, "{name} {nums:?}");
            }
        }
    }

    #[test]
    fn find_max_length() {
        let cases = [
            (vec![0, 1], 2),
            (vec![0, 1, 0], 2),
            (vec![0, 0, 0, 1, 1, 1], 6),
            (vec![0, 1, 1, 0, 1, 1, 1], 4),
            (vec![0, 0, 0], 0),
            (vec![1, 1, 1], 0),
            (vec![0], 0),
            (vec![], 0),
        ];
        for (name, f) in LENGTHS {
            for (nums, want) in &cases {
                assert_eq!(f(nums.clone()), *want, "{name} {nums:?}");
            }
        }
    }

    #[test]
    fn subarray_sum() {
        let cases = [
            (vec![1, 1, 1], 2, 2),
            (vec![1, 2, 3], 3, 2),
            (vec![1, -1, 0], 0, 3),
            (vec![3, 4, 7, 2, -3, 1, 4, 2], 7, 4),
            (vec![5], 5, 1),
            (vec![5], 3, 0),
            (vec![0, 0, 0], 0, 6),
            (vec![1, 2, 3], 10, 0),
        ];
        for (name, f) in SUBARRAY_SUMS {
            for (nums, k, want) in &cases {
                assert_eq!(f(nums.clone(), *k), *want, "{name} {nums:?} k={k}");
            }
        }
    }

    #[test]
    fn num_subarrays_with_sum() {
        let cases = [
            (vec![1, 0, 1, 0, 1], 2, 4),
            (vec![0, 0, 0, 0, 0], 0, 15),
            (vec![1, 0, 1], 1, 4),
            (vec![1, 1, 1], 0, 0),
            (vec![1, 1, 1], 3, 1),
            (vec![1], 1, 1),
            (vec![0], 1, 0),
        ];
        for (name, f) in BINARY_SUMS {
            for (nums, goal, want) in &cases {
                assert_eq!(f(nums.clone(), *goal), *want, "{name} {nums:?} goal={goal}");
            }
        }
    }

    #[test]
    fn check_subarray_sum() {
        let cases = [
            (vec![23, 2, 4, 6, 7], 6, true),
            (vec![23, 2, 6, 4, 7], 6, true),
            (vec![23, 2, 6, 4, 7], 13, false),
            (vec![0, 0], 7, true),
            (vec![0, 0], 1, true),
            (vec![3, 3], 3, true),
            (vec![6], 6, false),
            (vec![1, 2], 5, false),
            (vec![5, 1, 5], 5, false), // remainder 1 repeats one index apart
            (vec![1, 2, 3], 3, true),
        ];
        for (name, f) in CHECKS {
            for (nums, k, want) in &cases {
                assert_eq!(f(nums.clone(), *k), *want, "{name} {nums:?} k={k}");
            }
        }
    }

    #[test]
    fn matches_brute() {
        let mut rng = Rng(238);
        for _ in 0..500 {
            let n = 2 + rng.below(11) as usize;
            let nums = rng.vec(n, -3, 3);
            for (name, f) in PRODUCTS {
                assert_eq!(f(nums.clone()), product_brute(&nums), "{name} {nums:?}");
            }

            let n = 1 + rng.below(40) as usize;
            let bits = rng.vec(n, 0, 1);
            for (name, f) in LENGTHS {
                assert_eq!(f(bits.clone()), max_length_brute(&bits), "{name} {bits:?}");
            }

            let goal = rng.between(0, n as i32);
            for (name, f) in BINARY_SUMS {
                let want = subarrays_summing_to(&bits, goal);
                assert_eq!(f(bits.clone(), goal), want, "{name} {bits:?} goal={goal}");
            }

            let n = 1 + rng.below(40) as usize;
            let (signed, k) = (rng.vec(n, -5, 5), rng.between(-10, 10));
            for (name, f) in SUBARRAY_SUMS {
                let want = subarrays_summing_to(&signed, k);
                assert_eq!(f(signed.clone(), k), want, "{name} {signed:?} k={k}");
            }

            let n = 1 + rng.below(30) as usize;
            let (non_neg, k) = (rng.vec(n, 0, 20), rng.between(1, 15));
            for (name, f) in CHECKS {
                let want = check_brute(&non_neg, k);
                assert_eq!(f(non_neg.clone(), k), want, "{name} {non_neg:?} k={k}");
            }
        }
    }

    #[test]
    fn product_largest_input() {
        // n = 10^5; every prefix and suffix product fits in i32: ±1s and 30 twos
        let mut rng = Rng(1);
        let mut nums: Vec<i32> = (0..100_000).map(|_| rng.between(0, 1) * 2 - 1).collect();
        let mut twos = 0;
        while twos < 30 {
            let i = rng.below(nums.len() as u64) as usize;
            if nums[i] != 2 {
                nums[i] = 2;
                twos += 1;
            }
        }
        let total: i32 = nums.iter().product();
        let want: Vec<i32> = nums.iter().map(|&num| total / num).collect(); // exact
        for (name, f) in PRODUCTS {
            assert_eq!(f(nums.clone()), want, "{name}");
        }

        // one zero: every answer is 0 except at the zero
        let zero_at = rng.below(nums.len() as u64) as usize;
        let mut want = vec![0; nums.len()];
        want[zero_at] = total / nums[zero_at];
        nums[zero_at] = 0;
        for (name, f) in PRODUCTS {
            assert_eq!(f(nums.clone()), want, "{name} with a zero");
        }
    }

    #[test]
    fn find_max_length_largest_input() {
        let n = 100_000;
        let mut nums = vec![0; n / 2];
        nums.resize(n, 1);
        for (name, f) in LENGTHS {
            assert_eq!(f(nums.clone()), n as i32, "{name}");
        }
        let nums = Rng(2).vec(n, 0, 1);
        assert_eq!(
            Solution::find_max_length(nums.clone()),
            Solution::find_max_length_alt(nums.clone())
        );
        assert_eq!(
            Solution::find_max_length(nums[..1000].to_vec()),
            max_length_brute(&nums[..1000])
        );
    }

    #[test]
    fn subarray_sum_largest_input() {
        let n = 20_000;
        let every = (n * (n + 1) / 2) as i32; // 200,010,000 subarrays
        for (name, f) in SUBARRAY_SUMS {
            assert_eq!(f(vec![0; n], 0), every, "{name}");
        }
        let nums = Rng(3).vec(n, -1000, 1000);
        assert_eq!(
            Solution::subarray_sum(nums.clone(), 7),
            Solution::subarray_sum_naive(nums.clone(), 7)
        );
        assert_eq!(
            Solution::subarray_sum(nums[..1000].to_vec(), 7),
            subarrays_summing_to(&nums[..1000], 7)
        );
    }

    #[test]
    fn num_subarrays_with_sum_largest_input() {
        let n = 30_000;
        let every = (n * (n + 1) / 2) as i32; // 450,015,000 subarrays
        assert_eq!(Solution::num_subarrays_with_sum(vec![0; n], 0), every);
        assert_eq!(Solution::num_subarrays_with_sum(vec![1; n], n as i32), 1);
        assert_eq!(
            Solution::num_subarrays_with_sum(vec![1; n], 100),
            n as i32 - 99
        );
        let short = Rng(4).vec(1000, 0, 1);
        assert_eq!(
            Solution::num_subarrays_with_sum(short.clone(), 40),
            subarrays_summing_to(&short, 40)
        );
    }

    #[test]
    fn check_subarray_sum_largest_input() {
        let n = 100_000;
        // sums of 1s are lengths 2..n: only the whole array is a multiple of n
        assert!(Solution::check_subarray_sum(vec![1; n], n as i32));
        assert!(!Solution::check_subarray_sum(vec![1; n], n as i32 + 1));
        // sums reach 10^14; 2^31-1 is prime and divides no L·10^9 for L <= n
        assert!(!Solution::check_subarray_sum(
            vec![1_000_000_000; n],
            i32::MAX
        ));
        let short = Rng(5).vec(1000, 0, 1_000_000_000);
        assert_eq!(
            Solution::check_subarray_sum(short.clone(), i32::MAX),
            check_brute(&short, i32::MAX)
        );
        assert_eq!(
            Solution::check_subarray_sum_naive(short.clone(), i32::MAX),
            check_brute(&short, i32::MAX)
        );
    }
}
