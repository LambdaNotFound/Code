package stack

import (
	"math/rand"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_longestValidParentheses(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected int
	}{
		{"leetcode_1", "(()", 2},
		{"leetcode_2", ")()())", 4},
		{"empty", "", 0},
		{"all_open", "(((", 0},
		{"all_close", ")))", 0},
		{"full_match", "()()", 4},
		{"nested", "(())", 4},
		{"complex", "()(())", 6},
		{"trailing_open", "()((", 2},
		{"single_pair", "()", 2},
		{"interleaved", "())()(", 2},
		{"unmatched_open_left", "(()(((()", 2},
		{"joined_groups", ")(((((()())()()))()(()))(", 22},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, longestValidParentheses(tt.s), "stack")
			assert.Equal(t, tt.expected, longestValidParenthesesDP(tt.s), "dp")
			assert.Equal(t, tt.expected, longestValidParenthesesTwoPointers(tt.s), "two_pointers")
		})
	}
}

func Test_minRemoveToMakeValid(t *testing.T) {
	testCases := []struct {
		name     string
		s        string
		expected string
	}{
		{
			name:     "already valid",
			s:        "a(b)c",
			expected: "a(b)c",
		},
		{
			name:     "remove extra closing",
			s:        "a)b(c)d",
			expected: "ab(c)d",
		},
		{
			name: "remove extra opening",
			s:    "a(b(c",
			// Our implementation removes all unmatched '(' producing a fully pruned string.
			// "a(b(c" -> "abc"
			expected: "abc",
		},
		{
			name: "mixed invalid",
			s:    ")a(b))c(",
			// After removing all unmatched parentheses our implementation returns "a(b)c".
			expected: "a(b)c",
		},
		{
			name:     "only parentheses open",
			s:        "(()",
			expected: "()",
		},
		{
			name:     "only parentheses invalid",
			s:        "))((",
			expected: "",
		},
		{
			name:     "single open",
			s:        "(",
			expected: "",
		},
		{
			name:     "letters only",
			s:        "abcde",
			expected: "abcde",
		},
		{
			name:     "nested complex",
			s:        "a((b)c)d)",
			expected: "a((b)c)d",
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, minRemoveToMakeValid(tc.s))
		})
	}
}

func Test_minAddToMakeValid(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected int
	}{
		{"already_valid", "()", 0},
		{"already_valid_nested", "(())", 0},
		{"missing_close", "(", 1},
		{"missing_open", ")", 1},
		{"both_missing", "())((", 3},
		{"leetcode_1", "())", 1},
		{"leetcode_2", "(((", 3},
		{"all_open", "((((", 4},
		{"all_close", "))))", 4},
		{"interleaved_invalid", "))((", 4},
		{"mixed", "()))((", 4},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, minAddToMakeValid(tt.s))
		})
	}
}

func Test_isValid(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected bool
	}{
		{"single_pair", "()", true},
		{"multiple_types", "()[]{}", true},
		{"wrong_order", "(]", false},
		{"nested", "([{}])", true},
		{"only_open", "(((", false},
		{"only_close", ")))", false},
		{"mismatch", "([)]", false},
		{"single_open", "(", false},
		{"close_before_open", "){", false},
		{"extra_close", "())", false},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, isValid(tt.s))
		})
	}
}

// ---- brute-force oracles ----

// balanced reports whether the '(' and ')' in s match; other bytes are
// ignored.
func balanced(s string) bool {
	depth := 0
	for i := 0; i < len(s); i++ {
		switch s[i] {
		case '(':
			depth++
		case ')':
			depth--
			if depth < 0 {
				return false
			}
		}
	}
	return depth == 0
}

// longestValidBrute checks every even-length substring.
func longestValidBrute(s string) int {
	best := 0
	for i := 0; i < len(s); i++ {
		for j := i + 2; j <= len(s); j += 2 {
			if j-i > best && balanced(s[i:j]) {
				best = j - i
			}
		}
	}
	return best
}

// minRemovalsBrute tries every subset of positions to delete. The fewest
// deletions that balance s also equal the fewest insertions: each
// unmatched parenthesis needs one or the other.
func minRemovalsBrute(s string) int {
	best := len(s)
	for mask := 0; mask < 1<<len(s); mask++ {
		var kept strings.Builder
		removed := 0
		for i := 0; i < len(s); i++ {
			if mask>>i&1 == 1 {
				removed++
			} else {
				kept.WriteByte(s[i])
			}
		}
		if removed < best && balanced(kept.String()) {
			best = removed
		}
	}
	return best
}

func isSubsequence(sub, s string) bool {
	j := 0
	for i := 0; i < len(s) && j < len(sub); i++ {
		if s[i] == sub[j] {
			j++
		}
	}
	return j == len(sub)
}

// validBrute deletes adjacent matching pairs until none is left.
func validBrute(s string) bool {
	pairs := strings.NewReplacer("()", "", "[]", "", "{}", "")
	for {
		next := pairs.Replace(s)
		if next == s {
			return s == ""
		}
		s = next
	}
}

func Test_parentheses_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	for it := 0; it < 2000; it++ {
		// 32
		p := randString(r, "()", 0, 14)
		want32 := longestValidBrute(p)
		assert.Equal(t, want32, longestValidParentheses(p), "32 stack %q", p)
		assert.Equal(t, want32, longestValidParenthesesDP(p), "32 dp %q", p)
		assert.Equal(t, want32, longestValidParenthesesTwoPointers(p), "32 two pointers %q", p)

		// 921
		p = randString(r, "()", 1, 12)
		assert.Equal(t, minRemovalsBrute(p), minAddToMakeValid(p), "921 %q", p)

		// 1249: any answer counts if it is a balanced subsequence with the
		// fewest removals
		q := randString(r, "()a", 1, 12)
		got := minRemoveToMakeValid(q)
		assert.True(t, balanced(got) && isSubsequence(got, q), "1249 %q -> %q", q, got)
		assert.Equal(t, minRemovalsBrute(q), len(q)-len(got), "1249 %q -> %q", q, got)

		// 20
		v := randString(r, "()[]{}", 1, 10)
		assert.Equal(t, validBrute(v), isValid(v), "20 %q", v)
	}
}

func Test_parentheses_largeInputs(t *testing.T) {
	// 32 at 3·10^4
	type method struct {
		name string
		f    func(string) int
	}
	methods := []method{
		{"stack", longestValidParentheses},
		{"dp", longestValidParenthesesDP},
		{"two_pointers", longestValidParenthesesTwoPointers},
	}
	cases32 := []struct {
		s    string
		want int
	}{
		{strings.Repeat("()", 15000), 30000},
		{strings.Repeat("(", 15000) + strings.Repeat(")", 15000), 30000},
		{"(" + strings.Repeat("()", 14999), 29998},
		{strings.Repeat("()", 7499) + ")" + strings.Repeat("()", 7500), 15000},
		{strings.Repeat(")(", 15000), 29998},
		{strings.Repeat(")", 15000) + strings.Repeat("(", 15000), 0},
	}
	for _, c := range cases32 {
		for _, m := range methods {
			assert.Equal(t, c.want, m.f(c.s), "32 %s len %d", m.name, len(c.s))
		}
	}

	// 1249 at 10^5
	assert.Equal(t, strings.Repeat("a", 50000), minRemoveToMakeValid(strings.Repeat("(a", 50000)))
	assert.Equal(t, "", minRemoveToMakeValid(strings.Repeat(")", 50000)+strings.Repeat("(", 50000)))
	nested := strings.Repeat("(", 50000) + strings.Repeat(")", 50000)
	assert.Equal(t, nested, minRemoveToMakeValid(nested))

	// 921 at 1000
	assert.Equal(t, 1000, minAddToMakeValid(strings.Repeat(")", 500)+strings.Repeat("(", 500)))

	// 20 at 10^4
	open := strings.Repeat("([{", 1666)
	closeAll := strings.NewReplacer("(", ")", "[", "]", "{", "}").Replace(reverse(open))
	assert.True(t, isValid(open+closeAll))
	assert.False(t, isValid(open+closeAll[1:]+")"))
}
