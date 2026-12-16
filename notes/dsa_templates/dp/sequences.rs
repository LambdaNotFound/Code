//! Sequence DP: dp\[i\]\[j\] describes the prefixes a\[..i\] and b\[..j\], with
//! a row and column of padding for the empty prefixes. The cell rule looks
//! at the last characters: match, or drop one from either side. LIS closes
//! the module.

fn lcs_table(a: &[u8], b: &[u8]) -> Vec<Vec<usize>> {
    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                // SLOT: the cell rule
                dp[i - 1][j - 1] + 1
            } else {
                dp[i - 1][j].max(dp[i][j - 1])
            };
        }
    }
    dp
}

/// LCS length. 1143, 583, 712, 1035.
pub fn longest_common_subsequence(a: &str, b: &str) -> usize {
    lcs_table(a.as_bytes(), b.as_bytes())[a.len()][b.len()]
}

/// One LCS, by walking the table back from the bottom-right. 1092.
pub fn lcs_string(a: &str, b: &str) -> String {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let dp = lcs_table(a, b);
    let mut out = Vec::with_capacity(dp[a.len()][b.len()]);
    let (mut i, mut j) = (a.len(), b.len());
    while i > 0 && j > 0 {
        if a[i - 1] == b[j - 1] {
            out.push(a[i - 1]);
            i -= 1;
            j -= 1;
        } else if dp[i - 1][j] >= dp[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    out.reverse();
    String::from_utf8(out).expect("ASCII input")
}

/// Edit distance with one rolling row; `diag` saves dp\[i-1\]\[j-1\]. 72, 161.
pub fn min_distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut row: Vec<usize> = (0..=b.len()).collect(); // dp[0][j] = j inserts
    for i in 1..=a.len() {
        let mut diag = row[0]; // dp[i-1][0]
        row[0] = i; // dp[i][0] = i deletes
        for j in 1..=b.len() {
            let up = row[j]; // dp[i-1][j]
            row[j] = if a[i - 1] == b[j - 1] {
                diag
            } else {
                1 + diag.min(up).min(row[j - 1])
            };
            diag = up;
        }
    }
    row[b.len()]
}

/// Wildcard match: '?' one char, '*' any run. 44; 10 changes the '*' rule.
pub fn is_match(s: &str, p: &str) -> bool {
    let (s, p) = (s.as_bytes(), p.as_bytes());
    let mut dp = vec![vec![false; p.len() + 1]; s.len() + 1];
    dp[0][0] = true;
    for j in 1..=p.len() {
        dp[0][j] = dp[0][j - 1] && p[j - 1] == b'*';
    }
    for i in 1..=s.len() {
        for j in 1..=p.len() {
            dp[i][j] = match p[j - 1] {
                // SLOT: the pattern's cell rules
                b'*' => dp[i][j - 1] || dp[i - 1][j], // match nothing, or one more char
                c if c == b'?' || c == s[i - 1] => dp[i - 1][j - 1],
                _ => false,
            };
        }
    }
    dp[s.len()][p.len()]
}

/// Patience sorting: tails\[k\] = smallest tail of an increasing run of
/// length k+1. 300, 354.
pub fn length_of_lis(nums: &[i32]) -> usize {
    let mut tails: Vec<i32> = Vec::new();
    for &v in nums {
        let i = tails.partition_point(|&t| t < v); // SLOT: t <= v for non-decreasing
        if i == tails.len() {
            tails.push(v);
        } else {
            tails[i] = v;
        }
    }
    tails.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcs() {
        assert_eq!(longest_common_subsequence("abcde", "ace"), 3);
        assert_eq!(longest_common_subsequence("abc", "def"), 0);
        assert_eq!(lcs_string("abcde", "ace"), "ace");
        assert_eq!(lcs_string("abc", "def"), "");
    }

    #[test]
    fn edit_and_wildcard() {
        assert_eq!(min_distance("horse", "ros"), 3);
        assert_eq!(min_distance("intention", "execution"), 5);
        assert_eq!(min_distance("", "a"), 1);
        let cases = [
            ("aa", "a", false),
            ("aa", "*", true),
            ("cb", "?a", false),
            ("adceb", "*a*b", true),
            ("acdcb", "a*c?b", false),
            ("", "**", true),
        ];
        for (s, p, want) in cases {
            assert_eq!(is_match(s, p), want, "{s} {p}");
        }
    }

    #[test]
    fn lis() {
        assert_eq!(length_of_lis(&[10, 9, 2, 5, 3, 7, 101, 18]), 4);
        assert_eq!(length_of_lis(&[0, 1, 0, 3, 2, 3]), 4);
        assert_eq!(length_of_lis(&[7, 7, 7]), 1);
    }
}
