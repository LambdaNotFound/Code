//! String techniques that are not windows, tries or DP: expanding around
//! palindrome centres, two pointers with a skip, digit-by-digit arithmetic,
//! parsing with clamping, in-place run-length writing, and sorting by a
//! concatenation order.
//!
//! The inputs are ASCII, so the code works on `as_bytes()`; a `&str` can't
//! be indexed by position. Lines marked SLOT change from problem to problem.

/// Longest palindromic substring by expanding every centre. 5, 647.
pub fn longest_palindrome(s: &str) -> &str {
    let b = s.as_bytes();
    // Grows the palindrome b[lo..hi] while the bytes just outside it match.
    let expand = |mut lo: usize, mut hi: usize| {
        while lo > 0 && hi < b.len() && b[lo - 1] == b[hi] {
            lo -= 1;
            hi += 1;
        }
        (lo, hi)
    };
    let mut best = (0, 0);
    for i in 0..b.len() {
        for (lo, hi) in [expand(i, i + 1), expand(i, i)] {
            // odd centre (one byte), then even centre (the gap before i)
            if hi - lo > best.1 - best.0 {
                best = (lo, hi); // SLOT: what to do with each palindrome
            }
        }
    }
    &s[best.0..best.1]
}

/// Palindrome after deleting at most one byte; try both skips once. 680, 125.
pub fn valid_palindrome(s: &str) -> bool {
    let b = s.as_bytes();
    let is_pal = |x: &[u8]| x.iter().eq(x.iter().rev());
    let (mut lo, mut hi) = (0, b.len()); // half-open
    while lo + 1 < hi {
        if b[lo] != b[hi - 1] {
            return is_pal(&b[lo + 1..hi]) || is_pal(&b[lo..hi - 1]); // SLOT: skips allowed
        }
        lo += 1;
        hi -= 1;
    }
    true
}

/// Add digit strings in any base, last digit first, with a carry. 415, 67, 2, 445.
pub fn add_strings(a: &str, b: &str, base: u8) -> String {
    let (mut x, mut y) = (a.bytes().rev(), b.bytes().rev());
    let mut out = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0;
    loop {
        let (dx, dy) = (x.next(), y.next());
        if dx.is_none() && dy.is_none() && carry == 0 {
            break;
        }
        let sum = carry + dx.map_or(0, |d| d - b'0') + dy.map_or(0, |d| d - b'0');
        out.push(b'0' + sum % base);
        carry = sum / base;
    }
    out.reverse();
    String::from_utf8(out).expect("ASCII digits")
}

/// C-style atoi clamped to i32: spaces, one sign, digits. Clamping as soon
/// as the value passes i32::MAX keeps the i64 accumulator from overflowing. 8.
pub fn my_atoi(s: &str) -> i32 {
    let mut bytes = s.trim_start_matches(' ').bytes().peekable();
    let negative = match bytes.peek() {
        Some(b'-') => {
            bytes.next();
            true
        }
        Some(b'+') => {
            bytes.next();
            false
        }
        _ => false,
    };
    let mut n: i64 = 0;
    for c in bytes.take_while(u8::is_ascii_digit) {
        n = n * 10 + i64::from(c - b'0');
        if n > i64::from(i32::MAX) {
            return if negative { i32::MIN } else { i32::MAX };
        }
    }
    (if negative { -n } else { n }) as i32
}

/// Run-length encode in place with read/write pointers; return the length. 443.
pub fn compress(chars: &mut [char]) -> usize {
    let (mut read, mut write) = (0, 0);
    while read < chars.len() {
        let (ch, start) = (chars[read], read);
        while read < chars.len() && chars[read] == ch {
            read += 1;
        }
        chars[write] = ch;
        write += 1;
        let run = read - start;
        if run > 1 {
            // SLOT: what a run writes
            for d in run.to_string().chars() {
                chars[write] = d;
                write += 1;
            }
        }
    }
    write
}

/// Largest number from the list: a before b when a+b > b+a. 179.
pub fn largest_number(nums: &[i32]) -> String {
    let mut strs: Vec<String> = nums.iter().map(i32::to_string).collect();
    strs.sort_by(|a, b| format!("{b}{a}").cmp(&format!("{a}{b}"))); // SLOT: pairwise order
    if strs[0] == "0" {
        "0".to_string()
    } else {
        strs.concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palindromes() {
        assert_eq!(longest_palindrome("babad"), "bab");
        assert_eq!(longest_palindrome("cbbd"), "bb");
        assert_eq!(longest_palindrome("a"), "a");
        assert!(valid_palindrome("aba") && valid_palindrome("abca") && valid_palindrome("deeee"));
        assert!(!valid_palindrome("abc"));
    }

    #[test]
    fn digit_arithmetic() {
        assert_eq!(add_strings("11", "123", 10), "134");
        assert_eq!(add_strings("456", "77", 10), "533");
        assert_eq!(add_strings("0", "0", 10), "0");
        assert_eq!(add_strings("11", "1", 2), "100");
        assert_eq!(add_strings("1010", "1011", 2), "10101");
    }

    #[test]
    fn atoi() {
        let cases = [
            ("42", 42),
            ("   -042", -42),
            ("1337c0d3", 1337),
            ("0-1", 0),
            ("words and 987", 0),
            ("-91283472332", i32::MIN),
            ("2147483648", i32::MAX),
            ("+-12", 0),
            ("", 0),
        ];
        for (s, want) in cases {
            assert_eq!(my_atoi(s), want, "{s:?}");
        }
    }

    #[test]
    fn run_length() {
        for (s, want) in [("aabbccc", "a2b2c3"), ("a", "a"), ("abbbbbbbbbbbb", "ab12")] {
            let mut chars: Vec<char> = s.chars().collect();
            let n = compress(&mut chars);
            assert_eq!(chars[..n].iter().collect::<String>(), want);
        }
    }

    #[test]
    fn concatenation_order() {
        assert_eq!(largest_number(&[10, 2]), "210");
        assert_eq!(largest_number(&[3, 30, 34, 5, 9]), "9534330");
        assert_eq!(largest_number(&[0, 0]), "0");
    }
}
