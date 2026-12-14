//! LeetCode 68: Text Justification

pub struct Solution;

impl Solution {
    /**
     * 68. Text Justification
     *
     * Lay the words out in lines of exactly maxWidth characters. A line takes
     * as many words as fit with one space between them, and its spare spaces
     * are spread over its gaps as evenly as possible, extra ones going to the
     * leftmost gaps. A line with one word, and the last line, are
     * left-justified and padded with spaces on the right.
     *
     * How do you greedily pack words onto each line?
     * Given totalSpaces and gaps, how do you compute spacesPerGap and extraSpaces?
     * How do you handle the single word edge case on a line — no gaps to distribute spaces into?
     * How do you differentiate the last line from regular lines?
     *
     * Greedy: a word joins the line while its letters, one space per word
     * already there, and the new word fit. When it doesn't, the line is
     * justified: each gap gets spare / gaps spaces, and the first
     * spare % gaps gaps one more. The words left over after the loop are the
     * last line.
     *
     * Time: O(L), L the total length of the output
     * Space: O(L)
     * translated from go/dsa/string/text_justification.go
     */
    pub fn full_justify(words: Vec<String>, max_width: i32) -> Vec<String> {
        let max_width = max_width as usize;
        let justify = |line_words: &[String], line_letters: usize| -> String {
            if line_words.len() == 1 {
                // handle single word in a line
                return format!("{:<max_width$}", line_words[0]);
            }

            let gaps = line_words.len() - 1;
            let space_per_gap = (max_width - line_letters) / gaps;
            let space_extra = (max_width - line_letters) % gaps;
            let mut line = String::with_capacity(max_width);
            for (i, word) in line_words.iter().enumerate() {
                line += word;
                if i < gaps {
                    let spaces = space_per_gap + usize::from(i < space_extra);
                    line += &" ".repeat(spaces);
                }
            }
            line
        };

        let mut res = Vec::new();
        let mut line_words: Vec<String> = Vec::new();
        let mut line_letters = 0;
        for word in words {
            if line_letters + word.len() + line_words.len() > max_width {
                res.push(justify(&line_words, line_letters));
                line_words.clear();
                line_letters = 0;
            }
            line_letters += word.len();
            line_words.push(word);
        }

        // justify last line
        res.push(format!("{:<max_width$}", line_words.join(" ")));
        res
    }
}

/**
 * Tests: Go's cases from go/dsa/string/text_justification_test.go, and
 * random inputs checked against LeetCode's layout rules.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::string::string::tests::Rng;

    fn owned(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn full_justify() {
        let cases: &[(&[&str], i32, &[&str])] = &[
            (
                &[
                    "This",
                    "is",
                    "an",
                    "example",
                    "of",
                    "text",
                    "justification.",
                ],
                16,
                &["This    is    an", "example  of text", "justification.  "],
            ),
            (
                &["What", "must", "be", "acknowledgment", "shall", "be"],
                16,
                &["What   must   be", "acknowledgment  ", "shall be        "],
            ),
            (&["a", "b", "c"], 1, &["a", "b", "c"]),
            (&["hello"], 10, &["hello     "]),
            (&["ab", "cd", "ef"], 6, &["ab  cd", "ef    "]),
        ];
        for &(words, max_width, want) in cases {
            assert_eq!(
                Solution::full_justify(owned(words), max_width),
                want,
                "{words:?}"
            );
        }
    }

    /// LeetCode's rules: every line is maxWidth wide; the words appear in
    /// order; a line takes as many words as fit; a line with one word, and
    /// the last line, are left-justified; other lines spread their spaces
    /// evenly, extra ones on the left, with no trailing spaces.
    fn check_justified(words: &[String], max_width: usize, lines: &[String]) {
        let mut next = 0;
        for (li, line) in lines.iter().enumerate() {
            assert_eq!(line.len(), max_width, "line {li} {line:?}");
            let fields: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(fields, words[next..next + fields.len()], "line {li}");
            next += fields.len();

            let text = fields.join(" ");
            if li == lines.len() - 1 || fields.len() == 1 {
                assert_eq!(line, &format!("{text:<max_width$}"), "line {li}");
            } else {
                assert!(
                    next < words.len() && text.len() + 1 + words[next].len() > max_width,
                    "line {li} could take the next word"
                );
                let gaps: Vec<usize> = line
                    .split(|c: char| c != ' ')
                    .filter(|g| !g.is_empty())
                    .map(str::len)
                    .collect();
                assert_eq!(gaps.len(), fields.len() - 1, "line {li} {line:?}");
                assert!(
                    gaps.windows(2).all(|w| w[0] >= w[1]) && gaps[0] - gaps[gaps.len() - 1] <= 1,
                    "line {li} {line:?}"
                );
            }
        }
        assert_eq!(next, words.len());
    }

    #[test]
    fn full_justify_rules() {
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        for _ in 0..2000 {
            let max_width = rng.between(1, 20);
            let words: Vec<String> = (0..rng.between(1, 12))
                .map(|_| {
                    let letter = rng.string(1, 1, "xyz");
                    letter.repeat(rng.between(1, max_width))
                })
                .collect();
            let lines = Solution::full_justify(words.clone(), max_width as i32);
            check_justified(&words, max_width, &lines);
        }

        // LeetCode's largest: 300 words of up to 20 letters, maxWidth 100
        let words: Vec<String> = (0..300).map(|_| "w".repeat(rng.between(1, 20))).collect();
        let lines = Solution::full_justify(words.clone(), 100);
        check_justified(&words, 100, &lines);
    }
}
