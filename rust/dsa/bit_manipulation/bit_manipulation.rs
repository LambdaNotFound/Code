//! LeetCode bit manipulation problems

pub struct Solution;

impl Solution {
    /**
     * 371. Sum of Two Integers
     *
     * a ^ b is the sum of each digit without carry, and a & b is the carry at
     * each position. Add the carry, shifted one bit up, until none is left.
     *
     * A negative operand ends too: the carry moves one bit left each round,
     * and after at most 32 rounds it shifts out of the i32. Shifting bits out
     * of the top never panics in Rust; only a shift by 32 or more would.
     *
     * Time: O(1), at most 32 rounds Space: O(1)
     * translated from go/dsa/bit_manipulation/bit_manipulation.go
     */
    pub fn get_sum(a: i32, b: i32) -> i32 {
        let (mut sum, mut carry) = (a ^ b, a & b);
        while carry != 0 {
            carry <<= 1; // shift into the next bit up
            (sum, carry) = (sum ^ carry, sum & carry);
        }
        sum
    }

    /**
     * 191. Number of 1 Bits
     *
     * LeetCode guarantees 1 <= n <= 2^31 - 1. A negative n would never reach
     * 0, since >> on an i32 copies the sign bit. `n.count_ones()` is the
     * one-instruction version.
     *
     * Time: O(log n), one round per bit up to the highest set one Space: O(1)
     * translated from go/dsa/bit_manipulation/bit_manipulation.go
     */
    pub fn hamming_weight(mut n: i32) -> i32 {
        let mut count = 0;
        while n != 0 {
            count += n & 1;
            n >>= 1;
        }
        count
    }

    /**
     * 338. Counting Bits
     *
     * i has the bits of i >> 1, plus its own lowest bit.
     *
     * Time: O(n) Space: O(1) besides the output
     * translated from go/dsa/bit_manipulation/bit_manipulation.go
     */
    pub fn count_bits(n: i32) -> Vec<i32> {
        let n = n as usize;
        let mut ans = vec![0; n + 1];
        for i in 1..=n {
            ans[i] = ans[i >> 1] + (i & 1) as i32;
        }
        ans
    }

    /**
     * 268. Missing Number
     *
     * XOR of 1..n with every value: a ^ a = 0 and a ^ 0 = a, so each value
     * present cancels its index, and only the missing number is left.
     *
     * Time: O(n) Space: O(1)
     * translated from go/dsa/bit_manipulation/bit_manipulation.go
     */
    pub fn missing_number(nums: Vec<i32>) -> i32 {
        (1..).zip(&nums).fold(0, |ans, (i, &num)| ans ^ i ^ num)
    }

    /**
     * 190. Reverse Bits
     *
     * Reverses the 32 bits of n, one bit per round:
     * ans |= (n & 1) << (31 - i)
     *
     * The loop runs on u32, so >> brings in zeros and bit 31 is an ordinary
     * bit. LeetCode limits n to even values below 2^31, so the result fits
     * in an i32 too. `u32::reverse_bits` is the one-instruction version.
     *
     * Time: O(1), 32 rounds Space: O(1)
     * translated from go/dsa/bit_manipulation/bit_manipulation.go
     */
    pub fn reverse_bits(n: i32) -> i32 {
        let mut n = n as u32;
        let mut ans = 0u32;
        for i in 0..32 {
            ans |= (n & 1) << (31 - i);
            n >>= 1;
        }
        ans as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_sum() {
        let cases = [
            // same cases as Test_getSum in go/dsa/bit_manipulation/bit_manipulation_test.go
            (3, 5, 8),
            (1, 2, 3),
            (7, 0, 7),
            (0, 9, 9),
            (0, 0, 0),
            (-3, 5, 2),
            (4, -1, 3),
            (-2, -3, -5),
            (1000, 2000, 3000),
            (15, 1, 16),
            (-1, 1, 0), // the carry ripples off the top of the i32
            (-1000, 1000, 0),
            (-1000, -1000, -2000),
            (-1, -1, -2),
            (1000, -1000, 0),
        ];
        for (a, b, want) in cases {
            assert_eq!(Solution::get_sum(a, b), want, "{a} + {b}");
        }
    }

    #[test]
    fn hamming_weight() {
        let cases = [
            // same cases as Test_hammingWeight in go/dsa/bit_manipulation/bit_manipulation_test.go
            (0, 0),
            (1, 1),
            (2, 1),
            (3, 2),
            (7, 3),
            (8, 1),
            (0xFF, 8),
            (0xFFFF, 16),
            (1024, 1),
            (0b1010_1010, 4),
            (11, 3),
            (128, 1),
            (2147483645, 30),
            (i32::MAX, 31),
        ];
        for (n, want) in cases {
            assert_eq!(Solution::hamming_weight(n), want, "{n:#b}");
        }
    }

    #[test]
    fn count_bits() {
        let cases: [(i32, &[i32]); 6] = [
            // same cases as Test_countBits in go/dsa/bit_manipulation/bit_manipulation_test.go
            (0, &[0]),
            (1, &[0, 1]),
            (2, &[0, 1, 1]),
            (5, &[0, 1, 1, 2, 1, 2]),
            (8, &[0, 1, 1, 2, 1, 2, 2, 3, 1]),
            (13, &[0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3]),
        ];
        for (n, want) in cases {
            assert_eq!(Solution::count_bits(n), want, "n={n}");
        }
        let want: Vec<i32> = (0..=1000u32).map(|i| i.count_ones() as i32).collect();
        assert_eq!(Solution::count_bits(1000), want);
    }

    #[test]
    fn missing_number() {
        let cases: [(&[i32], i32); 7] = [
            // same cases as Test_missingNumber in go/dsa/bit_manipulation/bit_manipulation_test.go
            (&[3, 0, 1], 2),
            (&[0, 1], 2),
            (&[9, 6, 4, 2, 3, 5, 7, 0, 1], 8),
            (&[1], 0),
            (&[0], 1),
            (&[0, 1, 2, 3, 4], 5),
            (&[0, 1, 3, 4, 5], 2),
        ];
        for (nums, want) in cases {
            assert_eq!(Solution::missing_number(nums.to_vec()), want, "{nums:?}");
        }
    }

    #[test]
    fn reverse_bits() {
        // Go's cases as 32-bit patterns: 1 << 31 and 0xFFFFFFFF are outside
        // LeetCode's range, and as i32 they read as i32::MIN and -1
        let cases = [
            // same cases as Test_reverseBits in go/dsa/bit_manipulation/bit_manipulation_test.go
            (1u32, 1u32 << 31),
            (0, 0),
            (43261596, 964176192),
            (0xFFFF_FFFF, 0xFFFF_FFFF),
            (1 << 31, 1),
            (2147483644, 1073741822), // LeetCode example 2: 0x7FFFFFFC → 0x3FFFFFFE
        ];
        for (n, want) in cases {
            assert_eq!(Solution::reverse_bits(n as i32) as u32, want, "{n:#034b}");
            assert_eq!(n.reverse_bits(), want, "the standard library agrees");
        }
    }
}
