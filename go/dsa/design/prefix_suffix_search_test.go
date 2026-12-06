package design

import (
	"math/rand"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

type wordFilterer interface {
	F(pref string, suff string) int
}

var wordFilterSolutions = map[string]func([]string) wordFilterer{
	"trie": func(words []string) wordFilterer { wf := ConstructorWordFilter(words); return &wf },
	"map":  func(words []string) wordFilterer { wf := ConstructorWordFilterMap(words); return &wf },
}

/**
 * 745. Prefix and Suffix Search
 *
 * Test strategy:
 *   - LeetCode canonical example (single word "apple").
 *   - Exact full-word match for both prefix and suffix.
 *   - No-match cases: prefix exists but suffix doesn't, and vice versa.
 *   - Multiple words where the same (pref, suff) pair matches more than one word
 *     — the function must return the largest index.
 *   - Two distinct words with non-overlapping pref/suff combinations.
 *   - Single-character word: degenerate case where pref == suff == the word itself.
 *   - A random dictionary checked against a brute-force scan.
 */
func Test_WordFilter(t *testing.T) {
	for name, newFilter := range wordFilterSolutions {
		t.Run(name, func(t *testing.T) {
			t.Run("leetcode_example_single_word", func(t *testing.T) {
				wf := newFilter([]string{"apple"})
				assert.Equal(t, 0, wf.F("a", "e"))         // prefix "a", suffix "e"
				assert.Equal(t, 0, wf.F("apple", "apple")) // exact full match
				assert.Equal(t, 0, wf.F("ap", "le"))       // interior prefix and suffix
				assert.Equal(t, -1, wf.F("b", "e"))        // prefix not in dictionary
				assert.Equal(t, -1, wf.F("a", "b"))        // suffix not in dictionary
			})

			t.Run("return_largest_index_on_tie", func(t *testing.T) {
				// Both words share prefix "a" and suffix "b"; largest index must win.
				wf := newFilter([]string{"ab", "ab"})
				assert.Equal(t, 1, wf.F("a", "b"))
				assert.Equal(t, 1, wf.F("ab", "ab"))
			})

			t.Run("two_distinct_words", func(t *testing.T) {
				// "abc" at index 0, "xyz" at index 1 — no pref/suff overlap between them.
				wf := newFilter([]string{"abc", "xyz"})
				assert.Equal(t, 0, wf.F("a", "c"))  // only "abc" matches
				assert.Equal(t, 1, wf.F("x", "z"))  // only "xyz" matches
				assert.Equal(t, -1, wf.F("a", "z")) // cross-word: no single word satisfies both
			})

			t.Run("longer_suffix_supersedes_earlier_index", func(t *testing.T) {
				// "caab" (0) and "ccbca" (1): F("c","a") — "ccbca" ends with 'a', "caab" ends with 'b'.
				// Only index 1 qualifies; expect 1.
				wf := newFilter([]string{"caab", "ccbca"})
				assert.Equal(t, 1, wf.F("c", "a"))
				assert.Equal(t, 0, wf.F("c", "b")) // only "caab" ends with 'b'
				assert.Equal(t, -1, wf.F("z", "a"))
			})

			t.Run("single_char_word", func(t *testing.T) {
				wf := newFilter([]string{"a"})
				assert.Equal(t, 0, wf.F("a", "a"))  // pref == suff == word
				assert.Equal(t, -1, wf.F("b", "a")) // wrong prefix
				assert.Equal(t, -1, wf.F("a", "b")) // wrong suffix
			})

			t.Run("multiple_words_prefer_latest", func(t *testing.T) {
				// "ba" at 0, "ab" at 1, "ab" at 2. F("a","b") should return 2 (latest "ab").
				wf := newFilter([]string{"ba", "ab", "ab"})
				assert.Equal(t, 2, wf.F("a", "b"))
				assert.Equal(t, 0, wf.F("b", "a")) // only "ba" matches
			})

			t.Run("prefix_or_suffix_longer_than_every_word", func(t *testing.T) {
				wf := newFilter([]string{"ab"})
				assert.Equal(t, -1, wf.F("abc", "b"))
				assert.Equal(t, -1, wf.F("a", "cab"))
			})

			t.Run("random_dictionary_matches_brute_force", func(t *testing.T) {
				r := rand.New(rand.NewSource(745))
				word := func() string {
					b := make([]byte, 1+r.Intn(4))
					for i := range b {
						b[i] = byte('a' + r.Intn(3)) // three letters, so many words match
					}
					return string(b)
				}
				words := make([]string, 200)
				for i := range words {
					words[i] = word()
				}
				wf := newFilter(words)
				for q := 0; q < 500; q++ {
					pref, suff := word(), word()
					want := -1
					for i := len(words) - 1; i >= 0; i-- {
						if strings.HasPrefix(words[i], pref) && strings.HasSuffix(words[i], suff) {
							want = i
							break
						}
					}
					assert.Equal(t, want, wf.F(pref, suff), "F(%q, %q)", pref, suff)
				}
			})
		})
	}
}

func Test_charToIndex(t *testing.T) {
	assert.Equal(t, 0, charToIndex('a'))
	assert.Equal(t, 25, charToIndex('z'))
	assert.Equal(t, 26, charToIndex('#'))
}
