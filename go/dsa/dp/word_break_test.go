package dp

import (
	"math/rand/v2"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_wordBreak(t *testing.T) {
	testCases := []struct {
		name           string
		input_string   string
		input_wordDict []string
		expected       bool
	}{
		{"case 1", "leetcode", []string{"leet", "code"}, true},
		{"case 2", "applepenapple", []string{"apple", "pen"}, true},
		{"case 3", "catsandog", []string{"cats", "dog", "sand", "and", "cat"}, false},

		{
			name:           "single_word_match",
			input_string:   "hello",
			input_wordDict: []string{"hello"},
			expected:       true,
		},
		{
			name:           "no_match",
			input_string:   "hello",
			input_wordDict: []string{"world"},
			expected:       false,
		},
		{
			name:           "repeated_word",
			input_string:   "aaaa",
			input_wordDict: []string{"a", "aa"},
			expected:       true,
		},
		{
			name:           "word_used_multiple_times",
			input_string:   "appleapple",
			input_wordDict: []string{"apple"},
			expected:       true,
		},
		// carried over from go/dsa/trie/word_break_test.go, deleted as a duplicate
		{
			name:           "overlapping_prefixes",
			input_string:   "aaab",
			input_wordDict: []string{"a", "aa", "aaa"},
			expected:       false,
		},
		{
			name:           "two_single_letters",
			input_string:   "ab",
			input_wordDict: []string{"a", "b"},
			expected:       true,
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, wordBreak(tc.input_string, tc.input_wordDict))
			assert.Equal(t, tc.expected, wordBreakTrie(tc.input_string, tc.input_wordDict))
			assert.Equal(t, tc.expected, wordBreakCharIndex(tc.input_string, tc.input_wordDict))
		})
	}
}

func Test_wordBreak2(t *testing.T) {
	testCases := []struct {
		name           string
		input_string   string
		input_wordDict []string
		expected       []string
	}{
		{
			"case 1",
			"catsanddog",
			[]string{"cat", "cats", "and", "sand", "dog"},
			[]string{"cat sand dog", "cats and dog"},
		},
		{
			"case 2",
			"pineapplepenapple",
			[]string{"apple", "pen", "applepen", "pine", "pineapple"},
			[]string{"pine apple pen apple", "pineapple pen apple", "pine applepen apple"},
		},
		{
			"case 3",
			"catsandog",
			[]string{"cats", "dog", "sand", "and", "cat"},
			[]string{},
		},
		{
			name:           "single_word",
			input_string:   "hello",
			input_wordDict: []string{"hello"},
			expected:       []string{"hello"},
		},
		{
			name:           "repeated_word",
			input_string:   "aa",
			input_wordDict: []string{"a"},
			expected:       []string{"a a"},
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := wordBreak2(tc.input_string, tc.input_wordDict)
			assert.ElementsMatch(t, tc.expected, result)
		})
	}
}

func Test_wordBreakNoReuse(t *testing.T) {
	testCases := []struct {
		name           string
		input_string   string
		input_wordDict []string
		expected       bool
	}{
		{"case 1", "leetcode", []string{"leet", "code"}, true},
		{"case 2", "catsandog", []string{"cats", "dog", "sand", "and", "cat"}, false},
		{
			name:           "single_word_match",
			input_string:   "hello",
			input_wordDict: []string{"hello"},
			expected:       true,
		},
		{
			name:           "no_match",
			input_string:   "hello",
			input_wordDict: []string{"world"},
			expected:       false,
		},
		{
			name:           "word_used_multiple_times_unavailable",
			input_string:   "appleapple",
			input_wordDict: []string{"apple"},
			expected:       false,
		},
		{
			name:           "word_used_multiple_times_available",
			input_string:   "appleapple",
			input_wordDict: []string{"apple", "apple"},
			expected:       true,
		},
		{
			name:           "prefix_word_consumed_needed_later",
			input_string:   "abba",
			input_wordDict: []string{"ab", "a", "abb"},
			expected:       true,
		},
		{
			name:           "backback_single_back_unavailable",
			input_string:   "backback",
			input_wordDict: []string{"back"},
			expected:       false,
		},
		{
			// the follow-up's own examples, from the comment in word_break.go
			name:           "backback_back_listed_twice",
			input_string:   "backback",
			input_wordDict: []string{"back", "end", "backe", "front", "start", "back", "nds", "backend"},
			expected:       true,
		},
		{
			name:           "frontend",
			input_string:   "frontend",
			input_wordDict: []string{"back", "end", "backe", "front", "start", "back", "nds", "backend"},
			expected:       true,
		},
		{
			name:           "backwards",
			input_string:   "backwards",
			input_wordDict: []string{"back", "end", "backe", "front", "start", "back", "nds", "backend"},
			expected:       false,
		},
		{
			name:           "backend_with_extra_dict_entries",
			input_string:   "backend",
			input_wordDict: []string{"back", "end", "backe", "front", "start", "back", "nds", "backend"},
			expected:       true,
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, wordBreakNoReuse(tc.input_string, tc.input_wordDict))
		})
	}
}

var wordBreakFuncs = map[string]func(string, []string) bool{
	"prefix":     wordBreak,
	"char_index": wordBreakCharIndex,
	"trie":       wordBreakTrie,
}

func Test_wordBreak_versionsAgree(t *testing.T) {
	r := rand.New(rand.NewPCG(139, 0))
	randomWord := func(maxLen int) string {
		var b strings.Builder
		for range 1 + r.IntN(maxLen) {
			b.WriteByte('a' + byte(r.IntN(2)))
		}
		return b.String()
	}
	for trial := 0; trial < 300; trial++ {
		dict := make([]string, 1+r.IntN(4))
		for i := range dict {
			dict[i] = randomWord(3)
		}
		s := randomWord(12)
		want := wordBreak(s, dict)
		for name, brk := range wordBreakFuncs {
			assert.Equal(t, want, brk(s, dict), "%s: %q %v", name, s, dict)
		}
		// 140 lists sentences exactly when 139 says one exists
		assert.Equal(t, want, len(wordBreak2(s, dict)) > 0, "140: %q %v", s, dict)
	}
}

func Test_wordBreak_worstCase(t *testing.T) {
	// LeetCode's longest string, 300 characters: a's ending in a b that no word
	// covers, with words of every length up to 10, so every split is tried
	s := strings.Repeat("a", 299) + "b"
	dict := make([]string, 10)
	for i := range dict {
		dict[i] = strings.Repeat("a", i+1)
	}
	for name, brk := range wordBreakFuncs {
		assert.False(t, brk(s, dict), name)
		assert.True(t, brk(s[:299], dict), name)
	}
}
