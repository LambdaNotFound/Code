//! LeetCode simulation problems: read N characters given read4, called
//! once and called multiple times; and the stateful buffer pattern they share

pub struct Solution;

impl Solution {
    /**
     * 157. Read N Characters Given Read4
     *
     * A file can only be read through read4, which copies the next 4
     * characters (fewer at the end of the file) into buf4 and returns how
     * many it copied. Implement read(buf, n): copy up to n characters into
     * buf and return how many. read is called once.
     *
     * Call read4 until n characters are copied or it returns fewer than 4,
     * the end of the file, copying at most n - chars_read from each chunk.
     * Characters the last chunk holds past n are thrown away, which is fine
     * for a single call; 158 has to keep them.
     *
     * LeetCode provides read4; here it is a closure parameter, so each test
     * can pass its own file.
     *
     * Time: O(n)
     * Space: O(1), the 4-character chunk
     * translated from go/dsa/simulation/read4.go
     */
    pub fn read(buf: &mut [char], n: i32, mut read4: impl FnMut(&mut [char; 4]) -> i32) -> i32 {
        let n = n as usize;
        let mut buf4 = ['\0'; 4];
        let mut chars_read = 0;

        while chars_read < n {
            let count = read4(&mut buf4) as usize;
            // copy min(count, n - chars_read) chars
            let take = count.min(n - chars_read);
            buf[chars_read..chars_read + take].copy_from_slice(&buf4[..take]);
            chars_read += take;
            if count < 4 {
                break; // EOF
            }
        }
        chars_read as i32
    }
}

/**
 * 158. Read N Characters Given read4 II - Call Multiple Times
 *
 * The same read(buf, n), called many times on one file: each call
 * continues where the last one stopped.
 *
 * read4 hands over 4 characters at a time, so a call can fetch more than
 * it needs, and the rest belongs to the next call. Keep the chunk and how
 * far into it we are between calls:
 *     1. drain the chunk left over from earlier first
 *     2. once it is empty, refill it with read4, stopping at end of file
 * Copy through the chunk, never from read4 straight into buf, so nothing
 * past n is lost. LeetCode keeps this state in Solution; here it is
 * Read4, as in Go, and read4 is a closure parameter, as in 157.
 *
 * Time: O(n) per call
 * Space: O(1), the 4-character chunk
 * translated from go/dsa/simulation/read4.go
 */
#[derive(Default)]
pub struct Read4 {
    buffer: [char; 4],
    fetched_offset: usize,
    read_offset: usize,
}

impl Read4 {
    pub fn read(
        &mut self,
        buf: &mut [char],
        n: i32,
        mut read4: impl FnMut(&mut [char; 4]) -> i32,
    ) -> i32 {
        let n = n as usize;
        let mut write_count = 0;

        while write_count < n {
            if self.read_offset < self.fetched_offset {
                // 1. drain the buffer first
                buf[write_count] = self.buffer[self.read_offset];
                write_count += 1;
                self.read_offset += 1;
            } else {
                // 2. buffer exhausted, refill it
                self.fetched_offset = read4(&mut self.buffer) as usize;
                self.read_offset = 0;

                if self.fetched_offset == 0 {
                    break; // EOF
                }
            }
        }

        write_count as i32
    }
}

/**
 * The Stateful Buffer Pattern; not a LeetCode problem
 *
 * "An external source delivers data in chunks I don't control, but my caller wants a different amount each time."
 * 158 is this pattern with read4 as the source; here the source is a
 * paginated API, where fetch_page(cursor) returns one Page: its results
 * and the cursor of the next page, or None after the last. Go calls Page
 * Result, which would shadow Rust's own Result.
 *
 * state = {
 *     buf      // leftover from last external call
 *     cursor   // where are we in the external source
 * }
 *
 * Get(n):
 *     1. drain buf first
 *     2. if still need more AND source not exhausted → fetch externally
 *     3. stage fetch into buf (never directly into result)
 *     4. repeat
 *
 * Time: O(n + pages fetched) per call
 * Space: O(page size) for the staged page
 * translated from go/dsa/simulation/read4.go (ReadBuffer)
 */
#[derive(Default)]
pub struct ReadBuffer {
    buffer: Vec<i32>,
    fetched_offset: usize,
    read_offset: usize,

    exhausted: bool,
    cursor: usize,
}

/// One page from the paginated source.
pub struct Page {
    pub next_page: Option<usize>,
    pub results: Vec<i32>,
}

impl ReadBuffer {
    pub fn fetch(
        &mut self,
        num_result: usize,
        mut fetch_page: impl FnMut(usize) -> Page,
    ) -> Vec<i32> {
        let mut result = Vec::with_capacity(num_result);

        while result.len() < num_result {
            if self.read_offset < self.fetched_offset {
                // 1. drain buffer first
                result.push(self.buffer[self.read_offset]);
                self.read_offset += 1;
            } else {
                // 2. buffer exhausted, refill
                if self.exhausted {
                    break;
                }

                let page = fetch_page(self.cursor);
                match page.next_page {
                    None => self.exhausted = true,
                    Some(next) => self.cursor = next,
                }
                // 3. stage fetch into buf (never directly into result)
                self.fetched_offset = page.results.len();
                self.buffer = page.results;
                self.read_offset = 0;
            }
        }

        result
    }
}

/**
 * Tests: Go's cases from go/dsa/simulation/read4_test.go, a marker check
 * for writes past the returned count, random files and reads checked
 * against slicing at LeetCode's sizes, and random pages checked against
 * joining them.
 */
#[cfg(test)]
mod tests {
    use super::*;

    /// Stands in for LeetCode's read4: reads text sequentially, at most 4
    /// characters per call, and counts the calls.
    struct FakeFile {
        text: Vec<char>,
        pos: usize,
        calls: usize,
    }

    impl FakeFile {
        fn new(text: &str) -> Self {
            FakeFile {
                text: text.chars().collect(),
                pos: 0,
                calls: 0,
            }
        }

        fn read4(&mut self, buf4: &mut [char; 4]) -> i32 {
            self.calls += 1;
            let chunk = &self.text[self.pos..(self.pos + 4).min(self.text.len())];
            buf4[..chunk.len()].copy_from_slice(chunk);
            self.pos += chunk.len();
            chunk.len() as i32
        }
    }

    /// A paginated source over pages; page indices are the cursors.
    fn page_of(pages: &[Vec<i32>], page: usize) -> Page {
        match pages.get(page) {
            None => Page {
                next_page: None,
                results: vec![],
            },
            Some(results) => Page {
                next_page: (page + 1 < pages.len()).then_some(page + 1),
                results: results.clone(),
            },
        }
    }

    /// n characters plus 4 spare, all '#', to see writes past the count
    fn new_buf(n: i32) -> Vec<char> {
        vec!['#'; n as usize + 4]
    }

    fn assert_read(buf: &[char], got: i32, want: &str, context: &str) {
        let got = got as usize;
        assert_eq!(got, want.chars().count(), "count, {context}");
        assert_eq!(buf[..got].iter().collect::<String>(), want, "{context}");
        assert!(
            buf[got..].iter().all(|&c| c == '#'),
            "wrote past the returned count, {context}"
        );
    }

    #[test]
    fn read_buffer_fetch() {
        type Case = (&'static str, Vec<Vec<i32>>, Vec<usize>, Vec<Vec<i32>>);
        let cases: [Case; 11] = [
            (
                "single_page_fetch_partial",
                vec![vec![1, 2, 3, 4, 5]],
                vec![3],
                vec![vec![1, 2, 3]],
            ),
            (
                "single_page_fetch_exact",
                vec![vec![10, 20, 30]],
                vec![3],
                vec![vec![10, 20, 30]],
            ),
            (
                "single_page_fetch_over",
                vec![vec![7, 8]],
                vec![10],
                vec![vec![7, 8]],
            ),
            (
                "two_pages_single_fetch",
                vec![vec![1, 2, 3], vec![4, 5, 6]],
                vec![6],
                vec![vec![1, 2, 3, 4, 5, 6]],
            ),
            (
                "two_pages_two_fetches",
                vec![vec![1, 2, 3], vec![4, 5, 6]],
                vec![2, 4],
                vec![vec![1, 2], vec![3, 4, 5, 6]],
            ),
            (
                "three_pages_multiple_fetches",
                vec![vec![10, 20], vec![30, 40], vec![50, 60]],
                vec![1, 3, 2],
                vec![vec![10], vec![20, 30, 40], vec![50, 60]],
            ),
            ("empty_source", vec![], vec![5, 5], vec![vec![], vec![]]),
            (
                "fetch_after_exhaustion",
                vec![vec![1, 2]],
                vec![2, 3],
                vec![vec![1, 2], vec![]],
            ),
            (
                "one_item_at_a_time",
                vec![vec![1, 2], vec![3]],
                vec![1, 1, 1, 1],
                vec![vec![1], vec![2], vec![3], vec![]],
            ),
            (
                "empty_page_then_data",
                vec![vec![], vec![9, 8, 7]],
                vec![2],
                vec![vec![9, 8]],
            ),
            (
                "many_small_pages",
                vec![vec![1], vec![2], vec![3], vec![4], vec![5]],
                vec![5],
                vec![vec![1, 2, 3, 4, 5]],
            ),
        ];
        for (name, pages, requests, want) in cases {
            let mut rb = ReadBuffer::default();
            let got: Vec<Vec<i32>> = requests
                .iter()
                .map(|&n| rb.fetch(n, |page| page_of(&pages, page)))
                .collect();
            assert_eq!(got, want, "{name}");
        }
    }

    #[test]
    fn read_157() {
        let cases = [
            ("abc", 3, "abc"),                  // exactly the file
            ("abcde", 3, "abc"),                // less than the file
            ("abc", 6, "abc"),                  // more than the file
            ("abcd", 4, "abcd"),                // one full read4 call
            ("abcdefgh", 8, "abcdefgh"),        // two full read4 calls
            ("abcdefghijkl", 10, "abcdefghij"), // stop inside the third chunk
            ("", 5, ""),                        // empty file
            ("x", 1, "x"),
            ("abcdefghij", 1, "a"), // the rest of the chunk is dropped
        ];
        for (text, n, want) in cases {
            let mut file = FakeFile::new(text);
            let mut buf = new_buf(n);
            let got = Solution::read(&mut buf, n, |b| file.read4(b));
            assert_read(&buf, got, want, &format!("file {text:?} n={n}"));
        }
    }

    #[test]
    fn read_158() {
        let cases: [(&str, &[(i32, &str)]); 11] = [
            // LeetCode examples
            ("abc", &[(1, "a"), (2, "bc"), (4, "")]),
            ("abc", &[(4, "abc"), (1, "")]),
            // leftovers carry across a chunk boundary
            ("abcdefgh", &[(3, "abc"), (5, "defgh")]),
            ("abcde", &[(2, "ab"), (3, "cde")]),
            // many small reads
            (
                "abcdefghij",
                &[
                    (1, "a"),
                    (1, "b"),
                    (2, "cd"),
                    (4, "efgh"),
                    (4, "ij"),
                    (1, ""),
                ],
            ),
            // reads aligned to chunks
            ("abcdefgh", &[(4, "abcd"), (4, "efgh"), (4, "")]),
            // more than the file every call
            ("hi", &[(100, "hi"), (100, "")]),
            // empty file
            ("", &[(5, ""), (5, "")]),
            ("z", &[(1, "z"), (1, "")]),
            // one character at a time
            (
                "abcde",
                &[(1, "a"), (1, "b"), (1, "c"), (1, "d"), (1, "e"), (1, "")],
            ),
            // the leftover runs out, then end of file
            ("ab", &[(1, "a"), (1, "b"), (1, "")]),
        ];
        for (text, calls) in cases {
            let mut file = FakeFile::new(text);
            let mut reader = Read4::default();
            for (i, &(n, want)) in calls.iter().enumerate() {
                let mut buf = new_buf(n);
                let got = reader.read(&mut buf, n, |b| file.read4(b));
                assert_read(&buf, got, want, &format!("file {text:?} call {i} n={n}"));
            }
        }
    }

    // Random checks and LeetCode-size inputs: the file holds 1 to 500
    // letters and digits; 157 has 1 <= n <= 1000, 158 up to 10 calls of
    // n <= 500.

    /// xorshift64, so the tests need no crate for randomness
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % bound
        }

        /// a value in lo..=hi
        fn between(&mut self, lo: i32, hi: i32) -> i32 {
            lo + self.below((hi - lo + 1) as u64) as i32
        }

        fn file(&mut self, length: i32) -> String {
            const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
            (0..length)
                .map(|_| CHARS[self.below(CHARS.len() as u64) as usize] as char)
                .collect()
        }
    }

    #[test]
    fn read_157_matches_slicing() {
        let mut rng = Rng(157);
        for _ in 0..500 {
            let length = rng.between(1, 500);
            let text = rng.file(length);
            let n = if rng.below(2) == 0 {
                rng.between(1, 1000)
            } else {
                rng.between(1, 12)
            };
            let mut file = FakeFile::new(&text);
            let mut buf = new_buf(n);
            let got = Solution::read(&mut buf, n, |b| file.read4(b));
            let want = &text[..(n as usize).min(text.len())];
            assert_read(&buf, got, want, &format!("file {text:?} n={n}"));
            // no more chunks than it needs: ceil(n/4), or up to the short last one
            assert_eq!(
                file.calls,
                (n as usize).div_ceil(4).min(text.len() / 4 + 1),
                "read4 calls, n={n}"
            );
        }
    }

    #[test]
    fn read_158_matches_slicing() {
        // More calls than LeetCode's 10, to cross more chunks.
        let mut rng = Rng(158);
        for _ in 0..300 {
            let length = rng.between(1, 500);
            let text = rng.file(length);
            let mut file = FakeFile::new(&text);
            let (mut reader, mut pos) = (Read4::default(), 0);
            for call in 0..40 {
                let n = if rng.below(3) == 0 {
                    rng.between(1, 500)
                } else {
                    rng.between(1, 9)
                };
                let mut buf = new_buf(n);
                let got = reader.read(&mut buf, n, |b| file.read4(b));
                let want = &text[pos..(pos + n as usize).min(text.len())];
                assert_read(&buf, got, want, &format!("file {text:?} call {call} n={n}"));
                pos += want.len();
            }
        }
    }

    #[test]
    fn read_buffer_matches_joining() {
        let mut rng = Rng(159);
        for _ in 0..500 {
            let pages: Vec<Vec<i32>> = (0..rng.below(6))
                .map(|_| (0..rng.below(5)).map(|_| rng.between(0, 99)).collect()) // empty pages too
                .collect();
            let all = pages.concat();
            let (mut rb, mut pos) = (ReadBuffer::default(), 0);
            for call in 0..10 {
                let n = rng.below(7) as usize;
                let want = &all[pos..(pos + n).min(all.len())];
                assert_eq!(
                    rb.fetch(n, |page| page_of(&pages, page)),
                    want,
                    "pages {pages:?} call {call} n={n}"
                );
                pos += want.len();
            }
        }
    }
}
