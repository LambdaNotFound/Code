//! LeetCode design problems: encode and decode strings

/**
 * 271. Encode and Decode Strings
 *
 * Design an algorithm to encode a list of strings to a single string, and to
 * decode that string back to the original list. Strings may hold any of the
 * 256 ASCII characters, so no character is safe as a plain delimiter.
 *
 * Length prefix: each string becomes len + "#" + string. Decode reads digits
 * up to the first '#', then takes exactly len bytes, so a '#' or digits inside
 * a string are never mistaken for a prefix. The lengths count bytes, so every
 * cut lands on a character boundary of the UTF-8 the strings were.
 *
 * Time: O(total length) for both
 * Space: O(total length)
 * translated from go/dsa/design/encode_decode.go
 */
#[derive(Default)]
pub struct Codec;

impl Codec {
    pub fn new() -> Self {
        Codec
    }

    pub fn encode(&self, strs: Vec<String>) -> String {
        let mut encoded = String::new();
        for s in &strs {
            encoded.push_str(&s.len().to_string());
            encoded.push('#');
            encoded.push_str(s);
        }
        encoded
    }

    pub fn decode(&self, s: String) -> Vec<String> {
        let mut strs = Vec::new();
        let mut rest = s.as_str();
        while let Some(hash) = rest.find('#') {
            let len: usize = rest[..hash].parse().expect("a length before each '#'");
            let start = hash + 1;
            strs.push(rest[start..start + len].to_string());
            rest = &rest[start + len..];
        }
        strs
    }
}

/**
 * Tests: Go's cases from go/dsa/design/encode_decode_test.go, plus edge cases.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn strings(strs: &[&str]) -> Vec<String> {
        strs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn round_trip() {
        let long = "x".repeat(200); // a three-digit length
        let cases: [&[&str]; 13] = [
            // same cases as Test_EncodeDecodeStrings in go/dsa/design/encode_decode_test.go
            &["neet", "code", "love", "you"],
            &["Hello", "World"],
            &["", ""],
            &["hello"],
            &["a#b", "c#d"],
            &["10hello", "world"],
            &[],
            &[""],
            &["hello world", "foo#bar", "3#abc"],
            &["abcdefghijklmnop", "x"],
            &["\u{0}\u{1}#\u{ff}", "#", "##", "0#"],
            &[&long],
            &["é#ü", "日本"], // multibyte characters
        ];
        let codec = Codec::new();
        for strs in cases {
            assert_eq!(codec.decode(codec.encode(strings(strs))), strs, "{strs:?}");
        }
    }

    #[test]
    fn encode_format() {
        // same cases as Test_Encode_format
        let codec = Codec::new();
        assert_eq!(codec.encode(strings(&["Hello", "World"])), "5#Hello5#World");
        assert_eq!(codec.encode(strings(&["", "a#b"])), "0#3#a#b");
        assert_eq!(codec.encode(vec![]), "");
    }
}
