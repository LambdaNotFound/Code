//! Bit tricks: clearing the lowest set bit, counting bits with DP, XOR
//! cancellation, reversing bits, and addition without +. The integer types
//! have most of them built in (`count_ones`, `reverse_bits`,
//! `trailing_zeros`); these show what they do.
//! Rust's `<<` never panics on lost bits, only on a shift amount at or
//! above the width.

/// Set bits, one loop per set bit (Kernighan). 191, 231, 461.
pub fn hamming_weight(mut x: u32) -> u32 {
    let mut n = 0;
    while x != 0 {
        x &= x - 1; // clears the lowest set bit
        n += 1;
    }
    n
}

/// Set-bit count of every `i` in `[0, n]`: `res[i >> 1] + (i & 1)`. 338.
pub fn count_bits(n: usize) -> Vec<u32> {
    let mut res = vec![0; n + 1];
    for i in 1..=n {
        res[i] = res[i >> 1] + (i & 1) as u32;
    }
    res
}

/// The one value of `[0, n]` absent from `nums`; XOR cancels pairs. 268, 136.
pub fn missing_number(nums: &[i32]) -> i32 {
    (0..)
        .zip(nums)
        .fold(nums.len() as i32, |x, (i, &v)| x ^ i ^ v)
}

/// Reverses the 32 bits of `x`; same as `x.reverse_bits()`. 190.
pub fn reverse_bits(mut x: u32) -> u32 {
    let mut r = 0;
    for _ in 0..32 {
        r = (r << 1) | (x & 1);
        x >>= 1;
    }
    r
}

/// `a + b` without `+` or `-`. XOR is the sum without carries; the carries
/// shift left until none remain. 371.
pub fn get_sum(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        (a, b) = (a ^ b, (a & b) << 1);
    }
    a
}

/// Isolates the lowest set bit with `x & -x`. Fenwick trees, 260.
pub fn lowest_set_bit(x: i32) -> i32 {
    x & x.wrapping_neg()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counting() {
        assert_eq!(hamming_weight(0b1011), 3);
        assert_eq!(hamming_weight(0xFFFF_FFFD), 0xFFFF_FFFDu32.count_ones());
        assert_eq!(count_bits(5), [0, 1, 1, 2, 1, 2]);
    }

    #[test]
    fn xor_and_reverse() {
        assert_eq!(missing_number(&[3, 0, 1]), 2);
        assert_eq!(missing_number(&[9, 6, 4, 2, 3, 5, 7, 0, 1]), 8);
        let x = 0b0000_0010_1001_0100_0001_1110_1001_1100;
        assert_eq!(reverse_bits(x), 964_176_192);
        assert_eq!(reverse_bits(x), x.reverse_bits());
    }

    #[test]
    fn sum_and_lowest_bit() {
        assert_eq!(
            (get_sum(2, 3), get_sum(-2, 3), get_sum(-5, -7)),
            (5, 1, -12)
        );
        assert_eq!((lowest_set_bit(12), lowest_set_bit(7)), (4, 1));
    }
}
