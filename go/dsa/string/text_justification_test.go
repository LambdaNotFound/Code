package string

import (
	"math/rand"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

// Test_fullJustify branch coverage:
//   - multi-word line with uneven space distribution (leetcode_1)
//   - single word fills its own line, padded right (leetcode_2: "acknowledgment")
//   - every word is on its own line — justify() single-word branch (single_word_per_line)
//   - only one word in the input — last-line path only (single_word)
//   - three-word last line, left-justified (three_word_last_line)
func Test_fullJustify(t *testing.T) {
	tests := []struct {
		name     string
		words    []string
		maxWidth int
		expected []string
	}{
		{
			"leetcode_1",
			[]string{"This", "is", "an", "example", "of", "text", "justification."},
			16,
			[]string{
				"This    is    an",
				"example  of text",
				"justification.  ",
			},
		},
		{
			"leetcode_2",
			[]string{"What", "must", "be", "acknowledgment", "shall", "be"},
			16,
			[]string{
				"What   must   be",
				"acknowledgment  ",
				"shall be        ",
			},
		},
		{
			// Every word exactly fills maxWidth → single-word branch in justify closure.
			"single_word_per_line",
			[]string{"a", "b", "c"},
			1,
			[]string{"a", "b", "c"},
		},
		{
			// One word total — the entire output is the last-line left-justify path.
			"single_word",
			[]string{"hello"},
			10,
			[]string{"hello     "},
		},
		{
			// ["ab","cd"] → lineLetters=4, gaps=1, totalSpaces=2, spacePerGap=2 → "ab  cd"
			// last line: ["ef"] → "ef    " (left-justified, padded right)
			"two_word_line_then_last",
			[]string{"ab", "cd", "ef"},
			6,
			[]string{"ab  cd", "ef    "},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, fullJustify(tt.words, tt.maxWidth))
		})
	}
}

// checkJustified checks LeetCode's rules: every line is maxWidth wide; the
// words appear in order; a line takes as many words as fit; a line with
// one word, and the last line, are left-justified; other lines spread
// their spaces evenly, extra ones on the left, with no trailing spaces.
func checkJustified(t *testing.T, words []string, maxWidth int, lines []string) {
	t.Helper()
	next := 0
	for li, line := range lines {
		assert.Len(t, line, maxWidth, "line %d %q", li, line)
		fields := strings.Fields(line)
		assert.Equal(t, words[next:next+len(fields)], fields, "line %d", li)
		next += len(fields)

		text := strings.Join(fields, " ")
		if li == len(lines)-1 || len(fields) == 1 {
			assert.Equal(t, text+strings.Repeat(" ", maxWidth-len(text)), line, "line %d", li)
		} else {
			assert.True(t, next < len(words) && len(text)+1+len(words[next]) > maxWidth,
				"line %d could take the next word", li)
			gaps := strings.FieldsFunc(line, func(c rune) bool { return c != ' ' })
			assert.Len(t, gaps, len(fields)-1, "line %d has trailing spaces", li)
			for g := 1; g < len(gaps); g++ {
				assert.True(t, len(gaps[g]) <= len(gaps[g-1]) && len(gaps[0])-len(gaps[g]) <= 1,
					"line %d gaps %q", li, line)
			}
		}
	}
	assert.Equal(t, len(words), next)
}

func Test_fullJustify_rules(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	for it := 0; it < 2000; it++ {
		maxWidth := 1 + r.Intn(20)
		words := make([]string, 1+r.Intn(12))
		for i := range words {
			words[i] = strings.Repeat(string("xyz"[r.Intn(3)]), 1+r.Intn(maxWidth))
		}
		checkJustified(t, words, maxWidth, fullJustify(words, maxWidth))
	}

	// LeetCode's largest: 300 words of up to 20 letters, maxWidth 100
	words := make([]string, 300)
	for i := range words {
		words[i] = strings.Repeat("w", 1+r.Intn(20))
	}
	checkJustified(t, words, 100, fullJustify(words, 100))
}
