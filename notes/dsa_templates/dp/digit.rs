//! Digit DP: count integers in \[0, n\] with a digit property, building the
//! number from the left. State = (position, tight, property state); tight
//! means the prefix equals n's, capping the next digit. Only non-tight
//! states repeat, so only they are memoized. A range is
//! count(hi) - count(lo - 1).

/// Total 1 digits in 0..=n; the extra state is the 1s so far. 233, 902, 600.
pub fn count_digit_one(n: u64) -> u64 {
    fn count(
        digits: &[u8],
        pos: usize,
        ones: usize,
        tight: bool,
        memo: &mut [Vec<Option<u64>>],
    ) -> u64 {
        if pos == digits.len() {
            return ones as u64; // SLOT: what a finished number contributes
        }
        if let (false, Some(v)) = (tight, memo[pos][ones]) {
            return v; // only non-tight states are stored
        }
        let limit = if tight { digits[pos] - b'0' } else { 9 };
        let mut total = 0;
        for d in 0..=limit {
            let next_ones = ones + usize::from(d == 1); // SLOT: how a digit changes the state
            total += count(digits, pos + 1, next_ones, tight && d == limit, memo);
        }
        if !tight {
            memo[pos][ones] = Some(total);
        }
        total
    }
    let digits = n.to_string().into_bytes();
    let mut memo = vec![vec![None; digits.len() + 1]; digits.len()];
    count(&digits, 0, 0, true, &mut memo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            [
                count_digit_one(13),
                count_digit_one(0),
                count_digit_one(100)
            ],
            [6, 0, 21]
        );
    }

    #[test]
    fn matches_brute_force() {
        let mut ones = 0;
        for n in 0..=3000u64 {
            ones += n.to_string().bytes().filter(|&b| b == b'1').count() as u64;
            assert_eq!(count_digit_one(n), ones, "n = {n}");
        }
    }
}
