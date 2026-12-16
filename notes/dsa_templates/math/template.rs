//! Number theory: fast exponentiation (real and modular), GCD and LCM, and
//! the sieve of Eratosthenes. std has `f64::powi` and `pow`, but no gcd and
//! no modular pow. Lines marked SLOT change from problem to problem.

/// `x` to the `n` by binary exponentiation, O(log n). `n` widens to `i64`
/// first, because `-i32::MIN` overflows. 50.
pub fn my_pow(mut x: f64, n: i32) -> f64 {
    let mut n = i64::from(n);
    if n < 0 {
        (x, n) = (1.0 / x, -n);
    }
    let mut result = 1.0;
    while n > 0 {
        if n & 1 == 1 {
            result *= x;
        }
        x *= x;
        n >>= 1;
    }
    result
}

/// `base^exp mod m` in O(log exp). Products are computed in `u64` from
/// values below `m`, so they can't overflow for `m` < 2^32. 372, 1922.
pub fn mod_pow(base: u64, mut exp: u64, m: u64) -> u64 {
    let (mut result, mut base) = (1 % m, base % m);
    while exp > 0 {
        if exp & 1 == 1 {
            result = result * base % m;
        }
        base = base * base % m;
        exp >>= 1;
    }
    result
}

/// Euclid: `gcd(a, b) = gcd(b, a % b)`. 1071, 914, 365.
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Least common multiple; divide first. 2413.
pub fn lcm(a: u64, b: u64) -> u64 {
    a / gcd(a, b) * b
}

/// Which of `0..=n` are prime; cross out from `p*p`. O(n log log n). 204.
pub fn sieve(n: usize) -> Vec<bool> {
    let mut is_prime = vec![true; n + 1];
    for v in is_prime.iter_mut().take(2) {
        *v = false;
    }
    let mut p = 2;
    while p * p <= n {
        if is_prime[p] {
            for m in (p * p..=n).step_by(p) {
                is_prime[m] = false;
            }
        }
        p += 1;
    }
    is_prime
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powers() {
        assert_eq!(my_pow(2.0, 10), 1024.0);
        assert!((my_pow(2.1, 3) - 9.261).abs() < 1e-9);
        assert_eq!(my_pow(2.0, -2), 0.25);
        assert_eq!(my_pow(1.0, i32::MIN), 1.0);
        assert_eq!(mod_pow(2, 10, 1000), 24);
        assert_eq!(mod_pow(3, 200, 1_000_000_007), 136_318_165);
        assert_eq!(mod_pow(5, 0, 1), 0);
    }

    #[test]
    fn divisors_and_primes() {
        assert_eq!((gcd(12, 18), gcd(7, 0), lcm(4, 6)), (6, 7, 12));
        let primes: Vec<usize> = sieve(30)
            .iter()
            .enumerate()
            .filter(|&(_, &p)| p)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(primes, [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
        assert_eq!(sieve(0), [false]);
    }
}
