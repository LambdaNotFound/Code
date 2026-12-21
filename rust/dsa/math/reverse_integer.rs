//! LeetCode math problem: reverse integer

pub struct Solution;

impl Solution {
    /**
     * 7. Reverse Integer
     *
     * Reverse the digits of a signed 32-bit integer, or return 0 if the result
     * doesn't fit in one. 64-bit integers are not allowed.
     *
     * Move the last digit of x to the end of reversed until x runs out. Rust's
     * / and % truncate toward zero, so a negative x yields negative digits and
     * needs no separate case.
     *
     * Time: O(log x), one step per digit
     * Space: O(1)
     * translated from go/dsa/math/reverse_integer.go
     */
    pub fn reverse(mut x: i32) -> i32 {
        let mut reversed = 0;
        while x != 0 {
            // Would reversed * 10 overflow? Adding the digit can't: when
            // reversed is exactly i32::MAX / 10, this is the tenth digit, which
            // is x's first, and an i32 with ten digits starts with 1 or 2.
            if !(i32::MIN / 10..=i32::MAX / 10).contains(&reversed) {
                return 0;
            }
            reversed = reversed * 10 + x % 10;
            x /= 10;
        }
        reversed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reverse_by_string(x: i32) -> i32 {
        let digits: String = x.unsigned_abs().to_string().chars().rev().collect();
        let reversed = digits.parse::<i64>().unwrap() * i64::from(x.signum());
        i32::try_from(reversed).unwrap_or(0)
    }

    #[test]
    fn reverse() {
        let cases = [
            ("example 1", 123, 321),
            ("example 2: negative", -123, -321),
            ("example 3: trailing zero is dropped", 120, 21),
            ("zero", 0, 0),
            ("largest x overflows", i32::MAX, 0),
            ("smallest x overflows", i32::MIN, 0),
            ("largest result with ten digits", 1463847412, 2147483641),
            ("smallest result with ten digits", -1463847412, -2147483641),
            ("2147483651 is out of range", 1563847412, 0),
        ];
        for (name, x, expected) in cases {
            assert_eq!(Solution::reverse(x), expected, "{name}");
        }
    }

    #[test]
    fn reverse_matches_string() {
        let mut state: u64 = 7;
        let random = (0..20000).map(|_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 32) as i32
        });
        for x in (-2000..=2000).chain(random) {
            assert_eq!(Solution::reverse(x), reverse_by_string(x), "x={x}");
        }
    }
}
