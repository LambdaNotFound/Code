//! LeetCode math problem: palindrome number

pub struct Solution;

impl Solution {
    /**
     * 9. Palindrome Number
     *
     * Return whether x reads the same backward, without converting it to a
     * string.
     *
     * Move digits from the end of x to reversed_half until it is at least as
     * large as what is left, which happens at the middle. Reversing only half
     * can't overflow.
     *
     *     x = 1221: 1221|0 -> 122|1 -> 12|12, equal
     *     x = 12321: 12321|0 -> 1232|1 -> 123|12 -> 12|123, equal without the 3
     *
     * Time: O(log x), one step per digit
     * Space: O(1)
     * translated from go/dsa/math/palindrome_number.go
     */
    pub fn is_palindrome(mut x: i32) -> bool {
        // A trailing zero would need a leading one, which only 0 itself has.
        if x < 0 || (x % 10 == 0 && x != 0) {
            return false;
        }
        let mut reversed_half = 0;
        while x > reversed_half {
            reversed_half = reversed_half * 10 + x % 10;
            x /= 10;
        }
        // With an odd digit count, the middle digit ends reversed_half.
        x == reversed_half || x == reversed_half / 10
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_palindrome() {
        let cases = [
            ("example 1", 121, true),
            ("example 2: the minus sign counts", -121, false),
            ("example 3: 01 is not 10", 10, false),
            ("zero", 0, true),
            ("one digit", 7, true),
            ("even digit count", 1221, true),
            ("halves differ", 1231, false),
            ("trailing zeros", 1000, false),
            ("largest ten-digit palindrome in range", 2147447412, true),
            ("largest x", i32::MAX, false),
            ("smallest x", i32::MIN, false),
        ];
        for (name, x, expected) in cases {
            assert_eq!(Solution::is_palindrome(x), expected, "{name}");
        }
    }

    #[test]
    fn is_palindrome_matches_string() {
        let mut state: u64 = 9;
        let random = (0..5000).map(|_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 32) as i32
        });
        for x in (-200..=20000).chain(random) {
            let digits = x.to_string();
            let expected = digits.chars().eq(digits.chars().rev());
            assert_eq!(Solution::is_palindrome(x), expected, "x={x}");
        }
    }
}
