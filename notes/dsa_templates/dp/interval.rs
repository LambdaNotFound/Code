//! Interval DP: dp\[i\]\[j\] over s\[i..=j\], built from shorter intervals
//! inside it. Iterate i downward and j upward, or by length. Some problems
//! peel the ends (palindromes); others try every split point k (burst
//! balloons).

/// Palindromic substrings: ends match and the inside is a palindrome. 647, 5.
pub fn count_substrings(s: &str) -> usize {
    let b = s.as_bytes();
    let n = b.len();
    let mut pal = vec![vec![false; n]; n];
    let mut count = 0;
    for i in (0..n).rev() {
        for j in i..n {
            pal[i][j] = b[i] == b[j] && (j - i < 2 || pal[i + 1][j - 1]); // SLOT: interval rule
            count += usize::from(pal[i][j]);
        }
    }
    count
}

/// Matching ends add 2 to the inside; otherwise drop one end. 516, 1312.
pub fn longest_palindrome_subseq(s: &str) -> usize {
    let b = s.as_bytes();
    let n = b.len();
    let mut dp = vec![vec![0; n]; n];
    for i in (0..n).rev() {
        dp[i][i] = 1;
        for j in i + 1..n {
            dp[i][j] = if b[i] == b[j] {
                dp[i + 1][j - 1] + 2
            } else {
                dp[i + 1][j].max(dp[i][j - 1])
            };
        }
    }
    dp[0][n - 1]
}

/// Burst balloons: k is the LAST burst in the open interval (l, r). 312, 1039.
pub fn max_coins(nums: &[i32]) -> i32 {
    let v: Vec<i32> = std::iter::once(1)
        .chain(nums.iter().copied())
        .chain(std::iter::once(1))
        .collect();
    let n = v.len();
    let mut dp = vec![vec![0; n]; n];
    for length in 2..n {
        for l in 0..n - length {
            let r = l + length;
            dp[l][r] = (l + 1..r)
                .map(|k| dp[l][k] + dp[k][r] + v[l] * v[k] * v[r]) // SLOT: the split and its cost
                .max()
                .unwrap_or(0);
        }
    }
    dp[0][n - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palindromes() {
        assert_eq!(count_substrings("abc"), 3);
        assert_eq!(count_substrings("aaa"), 6);
        assert_eq!(longest_palindrome_subseq("bbbab"), 4);
        assert_eq!(longest_palindrome_subseq("cbbd"), 2);
        assert_eq!(longest_palindrome_subseq("a"), 1);
    }

    #[test]
    fn balloons() {
        assert_eq!(max_coins(&[3, 1, 5, 8]), 167);
        assert_eq!(max_coins(&[1, 5]), 10);
    }
}
