package topologicalsort

import (
	"math/rand"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

// sortedUnder reports whether words is sorted when letters rank by their
// position in order, comparing whole words: the first differing letter
// decides, and a word sorts after its own prefix.
func sortedUnder(order string, words []string) bool {
	rank := map[byte]int{}
	for i := 0; i < len(order); i++ {
		rank[order[i]] = i
	}
	for i := 0; i+1 < len(words); i++ {
		w1, w2 := words[i], words[i+1]
		j := 0
		for j < len(w1) && j < len(w2) && w1[j] == w2[j] {
			j++
		}
		if j == len(w2) {
			if len(w1) > len(w2) {
				return false
			}
			continue
		}
		if j < len(w1) && rank[w1[j]] > rank[w2[j]] {
			return false
		}
	}
	return true
}

// lettersOf returns the distinct letters in words, in sorted order.
func lettersOf(words []string) string {
	var seen [26]bool
	for _, w := range words {
		for i := 0; i < len(w); i++ {
			seen[w[i]-'a'] = true
		}
	}
	var b strings.Builder
	for i, ok := range seen {
		if ok {
			b.WriteByte(byte('a' + i))
		}
	}
	return b.String()
}

// assertValidAlienOrder checks that result holds each letter of words
// exactly once and nothing else, and that words is sorted under it.
func assertValidAlienOrder(t *testing.T, words []string, result string) {
	t.Helper()
	letters := []byte(result)
	sorted := lettersOf([]string{result})
	assert.Equal(t, lettersOf(words), sorted, "result %q must use the words' letters", result)
	assert.Len(t, letters, len(sorted), "result %q repeats a letter", result)
	assert.True(t, sortedUnder(result, words), "words %v are not sorted under %q", words, result)
}

// alienOrderBrute tries every ordering of the words' letters and reports
// whether any sorts the words.
func alienOrderBrute(words []string) bool {
	letters := []byte(lettersOf(words))
	var permute func(k int) bool
	permute = func(k int) bool {
		if k == len(letters) {
			return sortedUnder(string(letters), words)
		}
		for i := k; i < len(letters); i++ {
			letters[k], letters[i] = letters[i], letters[k]
			found := permute(k + 1)
			letters[k], letters[i] = letters[i], letters[k]
			if found {
				return true
			}
		}
		return false
	}
	return permute(0)
}

var alienOrderFuncs = map[string]func([]string) string{
	"alienOrder":    alienOrder,
	"alienOrderDFS": alienOrderDFS,
}

func Test_alienOrder(t *testing.T) {
	tests := []struct {
		name        string
		words       []string
		expectEmpty bool // true when the function must return ""
	}{
		{name: "leetcode_example2", words: []string{"z", "x"}},
		{name: "leetcode_example3_cycle", words: []string{"z", "x", "z"}, expectEmpty: true},
		{name: "prefix_invalid", words: []string{"abc", "ab"}, expectEmpty: true},
		{name: "prefix_chain_invalid", words: []string{"aaa", "aa", "a"}, expectEmpty: true},
		{name: "prefix_valid", words: []string{"ab", "abc"}},
		{name: "single_word", words: []string{"abc"}},
		{name: "all_same", words: []string{"aa", "aa"}},
		{name: "no_ordering_needed", words: []string{"a", "b", "c"}},
		// letters that appear only after the first difference still count
		{name: "unordered_tail_letters", words: []string{"ac", "bd"}},
		// the same rule twice, from two pairs
		{name: "repeated_rule", words: []string{"ab", "b", "ca", "cb"}},
		{name: "longer_cycle", words: []string{"ab", "bc", "ca", "ab"}, expectEmpty: true},
	}

	for name, fn := range alienOrderFuncs {
		for _, tt := range tests {
			t.Run(name+"/"+tt.name, func(t *testing.T) {
				got := fn(tt.words)
				if tt.expectEmpty {
					assert.Equal(t, "", got)
				} else {
					assertValidAlienOrder(t, tt.words, got)
				}
			})
		}
		// the rules fix the whole order: w<e, e<r, r<t, t<f
		t.Run(name+"/leetcode_example1", func(t *testing.T) {
			assert.Equal(t, "wertf", fn([]string{"wrt", "wrf", "er", "ett", "rftt"}))
		})
	}
}

func Test_alienOrder_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(7))
	empty, nonEmpty := 0, 0
	for iter := 0; iter < 3000; iter++ {
		alphabet := 1 + r.Intn(5)
		words := make([]string, 1+r.Intn(6))
		for i := range words {
			b := make([]byte, 1+r.Intn(4))
			for j := range b {
				b[j] = byte('a' + r.Intn(alphabet))
			}
			words[i] = string(b)
		}

		possible := alienOrderBrute(words)
		if possible {
			nonEmpty++
		} else {
			empty++
		}
		for name, fn := range alienOrderFuncs {
			got := fn(words)
			if !possible {
				if !assert.Equal(t, "", got, "%s(%q)", name, words) {
					return
				}
			} else {
				assertValidAlienOrder(t, words, got)
			}
		}
	}
	// both outcomes must be exercised
	assert.Greater(t, empty, 500)
	assert.Greater(t, nonEmpty, 500)
}

func Test_alienOrder_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(8))
	alphabet := []byte("abcdefghijklmnopqrstuvwxyz")
	r.Shuffle(len(alphabet), func(i, j int) { alphabet[i], alphabet[j] = alphabet[j], alphabet[i] })
	order := string(alphabet)

	// 26 one-letter words in the alien order force that exact order
	single := make([]string, 26)
	for i := range single {
		single[i] = string(order[i])
	}

	// LeetCode's limits: 100 words of 100 letters, sorted under the order
	words := make([]string, 100)
	for i := range words {
		b := make([]byte, 100)
		for j := range b {
			b[j] = order[r.Intn(26)]
		}
		words[i] = string(b)
	}
	// insertion sort under the alien order, so the test doesn't depend on
	// the code under test
	for i := 1; i < len(words); i++ {
		for j := i; j > 0 && !sortedUnder(order, []string{words[j-1], words[j]}); j-- {
			words[j-1], words[j] = words[j], words[j-1]
		}
	}
	// Repeating the first word after the 99th closes a cycle: adjacent
	// pairs chain words[0][0] up to words[98][0], then the last pair puts
	// words[98][0] before words[0][0].
	assert.NotEqual(t, words[0][0], words[98][0])
	broken := append(append([]string{}, words[:99]...), words[0])

	for name, fn := range alienOrderFuncs {
		t.Run(name, func(t *testing.T) {
			assert.Equal(t, order, fn(single))
			assertValidAlienOrder(t, words, fn(words))
			assert.Equal(t, "", fn(broken))
		})
	}
}
