//! LeetCode math problems: pow(x, n)

pub struct Solution;

impl Solution {
    /**
     * 50. Pow(x, n)
     *
     * Binary exponentiation: x^n is the product of x^(2^k) over the set bits k
     * of n. Each step multiplies x into the result when n's lowest bit is set,
     * then squares x and shifts n right. A negative n inverts x first. -n
     * overflows i32 at n = -2³¹, so the loop runs on n.unsigned_abs(), a u32
     * that holds 2³¹. The standard library's x.powi(n) is the built-in.
     *
     * Time: O(log n)
     * Space: O(1)
     * translated from go/dsa/math/pow.go
     */
    pub fn my_pow(x: f64, n: i32) -> f64 {
        let mut base = if n < 0 { 1.0 / x } else { x };
        let mut bits = n.unsigned_abs();
        let mut result = 1.0;
        while bits > 0 {
            if bits & 1 == 1 {
                result *= base; // current bit is set: multiply in base
            }
            base *= base; // square base for the next bit
            bits >>= 1;
        }
        result
    }

    // my_pow_recursive halves n the same way: x^n = (x^(n/2))², times x when n
    // is odd. Each call computes the half power once and squares it.
    // Time: O(log n)
    // Space: O(log n) for the call stack, 32 frames at most
    pub fn my_pow_recursive(x: f64, n: i32) -> f64 {
        fn power(x: f64, n: u32) -> f64 {
            if n == 0 {
                return 1.0;
            }
            let half = power(x, n >> 1);
            if n & 1 == 1 {
                half * half * x
            } else {
                half * half
            }
        }

        let base = if n < 0 { 1.0 / x } else { x };
        power(base, n.unsigned_abs())
    }
}

/**
 * Tests: Go's cases from go/dsa/math/pow_test.go for both versions, including
 * n = -2³¹, and checks against f64::powf on random inputs.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Pow = fn(f64, i32) -> f64;
    const METHODS: [(&str, Pow); 2] = [
        ("my_pow", Solution::my_pow),
        ("my_pow_recursive", Solution::my_pow_recursive),
    ];

    /// A relative error of 1e-9: each squaring roughly doubles the rounding
    /// error, so x^n's error grows with n, not with x^n's size.
    fn assert_close(want: f64, got: f64, what: &str) {
        if want == 0.0 {
            assert_eq!(got, 0.0, "{what}");
        } else {
            assert!(
                ((got - want) / want).abs() <= 1e-9,
                "{what}: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn my_pow() {
        // same cases as Test_myPow in go/dsa/math/pow_test.go
        let cases: [(f64, i32, f64); 14] = [
            (2.0, 10, 1024.0),
            (2.0, 0, 1.0),
            (5.0, 1, 5.0),
            (2.0, -2, 0.25),
            (1.0, 1000, 1.0),
            (0.0, 5, 0.0),
            (0.5, 3, 0.125),
            (-2.0, 4, 16.0),
            (-2.0, 3, -8.0),
            (1.00001, 100_000, 1.00001_f64.powf(100_000.0)),
            // LeetCode's extreme n: -2³¹ overflows when negated in 32 bits
            (1.0, i32::MIN, 1.0),
            (-1.0, i32::MIN, 1.0),
            (2.0, i32::MIN, 0.0),
            (-1.0, i32::MAX, -1.0),
        ];
        for (name, pow) in METHODS {
            for (x, n, want) in cases {
                assert_close(want, pow(x, n), &format!("{name}({x}, {n})"));
            }
        }
    }

    #[test]
    fn my_pow_matches_powf() {
        let mut state: u64 = 50;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        let mut uniform =
            |lo: f64, hi: f64| lo + (hi - lo) * next(1 << 30) as f64 / (1 << 30) as f64;
        let mut checked = 0;
        for trial in 0..2000 {
            let (x, n) = if trial % 2 == 0 {
                (uniform(-2.0, 2.0), uniform(-200.0, 201.0).floor() as i32)
            } else {
                // x near 1, |n| up to 10⁴
                (
                    uniform(0.99, 1.01),
                    uniform(-10_000.0, 10_001.0).floor() as i32,
                )
            };
            let want = x.powf(n.into());
            if want == 0.0 || want.abs() > 1e4 {
                continue; // LeetCode: |x^n| <= 10⁴
            }
            checked += 1;
            for (name, pow) in METHODS {
                assert_close(want, pow(x, n), &format!("{name}({x}, {n})"));
            }
        }
        assert!(checked > 1000, "only {checked} inputs in range");
    }
}
