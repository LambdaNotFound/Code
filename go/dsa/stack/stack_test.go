package stack

import (
	"math/rand"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_evalRPN(t *testing.T) {
	tests := []struct {
		name   string
		tokens []string
		want   int
	}{
		{"leetcode_example1", []string{"2", "1", "+", "3", "*"}, 9},
		{"leetcode_example2", []string{"4", "13", "5", "/", "+"}, 6},
		{"leetcode_example3", []string{"10", "6", "9", "3", "+", "-11", "*", "/", "*", "17", "+", "5", "+"}, 22},
		{"simple_subtraction", []string{"3", "4", "-"}, -1},
		{"negative_multiplication", []string{"-3", "4", "*"}, -12},
		{"division_truncate_positive", []string{"4", "3", "/"}, 1},
		{"division_truncate_negative_left", []string{"-7", "3", "/"}, -2},
		{"division_truncate_negative_right", []string{"7", "-3", "/"}, -2},
		{"single_number", []string{"42"}, 42},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.want, evalRPN(tt.tokens))
		})
	}
}

func Test_backspaceCompare(t *testing.T) {
	tests := []struct {
		name     string
		s, t_str string
		expected bool
	}{
		{"leetcode_1", "ab#c", "ad#c", true},
		{"leetcode_2", "ab##", "c#d#", true},
		{"leetcode_3", "a#c", "b", false},
		{"both_empty", "###", "##", true},
		{"no_backspace", "abc", "abc", true},
		{"different", "abc", "def", false},
		{"backspace_at_start", "#a", "a", true},
		{"skip_spans_letters", "a##b", "#b", true},
		{"prefix", "ab", "b", false},
		{"one_empty", "a#", "b", false},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, backspaceCompare(tt.s, tt.t_str), "stack")
			assert.Equal(t, tt.expected, backspaceCompareTwoPointers(tt.s, tt.t_str), "two_pointers")
		})
	}
}

func Test_asteroidCollision(t *testing.T) {
	tests := []struct {
		name      string
		asteroids []int
		expected  []int
	}{
		{"leetcode_1", []int{5, 10, -5}, []int{5, 10}},
		{"leetcode_2", []int{8, -8}, []int{}},
		{"leetcode_3", []int{10, 2, -5}, []int{10}},
		{"no_collision", []int{1, 2, 3}, []int{1, 2, 3}},
		{"all_left", []int{-1, -2, -3}, []int{-1, -2, -3}},
		{"mutual_destroy", []int{-2, -1, 1, 2}, []int{-2, -1, 1, 2}},
		{"chain", []int{1, -2, 2, -1}, []int{-2, 2}},
		{"apart", []int{-5, 5}, []int{-5, 5}},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, asteroidCollision(tt.asteroids))
		})
	}
}

func Test_removeDuplicates(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		k        int
		expected string
	}{
		{"leetcode_1", "abcd", 2, "abcd"},
		{"leetcode_2", "deeedbbcccbdaa", 3, "aa"},
		{"leetcode_3", "pbbcggttciiippooaais", 2, "ps"},
		{"no_removal", "abc", 3, "abc"},
		{"all_removed", "aaa", 3, ""},
		{"nested", "aaabbbccc", 3, ""},
		{"run_longer_than_k", "aaaaa", 2, "a"},
		{"cascade", "abbbaac", 3, "c"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, removeDuplicates(tt.s, tt.k), "removeDuplicates")
			assert.Equal(t, tt.expected, removeDuplicatesRescan(tt.s, tt.k), "removeDuplicatesRescan")
		})
	}
}

func Test_decodeString(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected string
	}{
		// LeetCode examples
		{"leetcode_1", "3[a]2[bc]", "aaabcbc"},
		{"leetcode_2", "3[a2[c]]", "accaccacc"},
		{"leetcode_3", "2[abc]3[cd]ef", "abcabccdcdcdef"},

		// Single bracket group
		{"single_repeat", "1[a]", "a"},
		{"k_equals_1", "1[abc]", "abc"},
		{"large_k", "10[a]", "aaaaaaaaaa"},

		// Nesting
		{"nested_repeat", "2[3[a]]", "aaaaaa"},
		{"triple_nested", "2[3[2[a]]]", "aaaaaaaaaaaa"}, // 2*3*2 = 12 a's
		{"nested_diff", "2[a3[b]]", "abbbabbb"},

		// Multiple adjacent groups
		{"two_groups", "2[a]3[b]", "aabbb"},
		{"three_groups", "1[a]2[b]3[c]", "abbccc"},

		// Letters outside brackets
		{"prefix_suffix", "x2[y]z", "xyyz"},
		{"no_brackets", "abc", "abc"},
		{"letters_between", "a2[b]c3[d]e", "abbcddde"},

		// Multi-char substrings
		{"multi_char", "2[ab]", "abab"},
		{"multi_char_nested", "2[a2[bc]]", "abcbcabcbc"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, decodeString(tt.s))
		})
	}
}

// ---- brute-force oracles ----

// rpnNode is a random expression tree: evaluating it directly is the
// oracle, and its postorder is the RPN input.
type rpnNode struct {
	op   byte // 0 for a number
	val  int
	l, r *rpnNode
}

func randRPN(r *rand.Rand, depth int) *rpnNode {
	if depth == 0 || r.Intn(3) == 0 {
		return &rpnNode{val: r.Intn(401) - 200}
	}
	return &rpnNode{op: "+-*/"[r.Intn(4)], l: randRPN(r, depth-1), r: randRPN(r, depth-1)}
}

// eval returns false for a division by zero or a value outside 32 bits,
// which LeetCode's inputs never have.
func (n *rpnNode) eval() (int, bool) {
	if n.op == 0 {
		return n.val, true
	}
	a, ok1 := n.l.eval()
	b, ok2 := n.r.eval()
	if !ok1 || !ok2 {
		return 0, false
	}
	var v int
	switch n.op {
	case '+':
		v = a + b
	case '-':
		v = a - b
	case '*':
		v = a * b
	default:
		if b == 0 {
			return 0, false
		}
		v = a / b
	}
	return v, v >= -1<<31 && v < 1<<31
}

func (n *rpnNode) tokens() []string {
	if n.op == 0 {
		return []string{strconv.Itoa(n.val)}
	}
	return append(append(n.l.tokens(), n.r.tokens()...), string(n.op))
}

// typedBrute deletes the first '#' and the letter before it, if any,
// until no '#' is left.
func typedBrute(s string) string {
	for {
		i := strings.IndexByte(s, '#')
		if i < 0 {
			return s
		}
		if i == 0 {
			s = s[1:]
		} else {
			s = s[:i-1] + s[i+1:]
		}
	}
}

// asteroidBrute resolves the first meeting pair, a right-mover then a
// left-mover, until there is none.
func asteroidBrute(a []int) []int {
	a = append([]int{}, a...)
	for {
		i := 0
		for i+1 < len(a) && !(a[i] > 0 && a[i+1] < 0) {
			i++
		}
		if i+1 >= len(a) {
			return a
		}
		switch {
		case a[i] > -a[i+1]:
			a = append(a[:i+1], a[i+2:]...)
		case a[i] < -a[i+1]:
			a = append(a[:i], a[i+1:]...)
		default:
			a = append(a[:i], a[i+2:]...)
		}
	}
}

// removeDuplicatesBrute deletes the first run of k equal letters until
// there is none.
func removeDuplicatesBrute(s string, k int) string {
	for i := 0; i+k <= len(s); i++ {
		if strings.Count(s[i:i+k], s[i:i+1]) == k {
			return removeDuplicatesBrute(s[:i]+s[i+k:], k)
		}
	}
	return s
}

var innermostGroup = regexp.MustCompile(`(\d+)\[([a-z]*)\]`)

// decodeBrute expands innermost groups, which hold no bracket, until none
// is left.
func decodeBrute(s string) string {
	for innermostGroup.MatchString(s) {
		s = innermostGroup.ReplaceAllStringFunc(s, func(m string) string {
			p := innermostGroup.FindStringSubmatch(m)
			k, _ := strconv.Atoi(p[1])
			return strings.Repeat(p[2], k)
		})
	}
	return s
}

func randString(r *rand.Rand, alphabet string, minLen, maxLen int) string {
	b := make([]byte, minLen+r.Intn(maxLen-minLen+1))
	for i := range b {
		b[i] = alphabet[r.Intn(len(alphabet))]
	}
	return string(b)
}

func Test_stack_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	for it := 0; it < 2000; it++ {
		// 150
		if n := randRPN(r, 4); true {
			if want, ok := n.eval(); ok {
				assert.Equal(t, want, evalRPN(n.tokens()), "150 %v", n.tokens())
			}
		}

		// 844
		s, u := randString(r, "ab#", 1, 10), randString(r, "ab#", 1, 10)
		want844 := typedBrute(s) == typedBrute(u)
		assert.Equal(t, want844, backspaceCompare(s, u), "844 %q %q", s, u)
		assert.Equal(t, want844, backspaceCompareTwoPointers(s, u), "844 two pointers %q %q", s, u)

		// 735
		asteroids := make([]int, 2+r.Intn(9))
		for i := range asteroids {
			asteroids[i] = (1 + r.Intn(5)) * (2*r.Intn(2) - 1)
		}
		in := append([]int{}, asteroids...)
		assert.Equal(t, asteroidBrute(asteroids), asteroidCollision(in), "735 %v", asteroids)

		// 1209
		k := 2 + r.Intn(3)
		d := randString(r, "abc", 1, 15)
		want1209 := removeDuplicatesBrute(d, k)
		assert.Equal(t, want1209, removeDuplicates(d, k), "1209 %q k=%d", d, k)
		assert.Equal(t, want1209, removeDuplicatesRescan(d, k), "1209 rescan %q k=%d", d, k)

		// 394
		var encode func(depth int) string
		encode = func(depth int) string {
			out := ""
			for i := 0; i < 1+r.Intn(3); i++ {
				if depth > 0 && r.Intn(2) == 0 {
					out += strconv.Itoa(1+r.Intn(12)) + "[" + encode(depth-1) + "]"
				} else {
					out += string("xyz"[r.Intn(3)])
				}
			}
			return out
		}
		if e := encode(3); len(e) <= 30 {
			assert.Equal(t, decodeBrute(e), decodeString(e), "394 %q", e)
		}
	}
}

func Test_stack_largeInputs(t *testing.T) {
	// 150: 10^4 tokens, once as a chain and once with every number pushed first
	chain := []string{"1"}
	deep := []string{}
	for i := 0; i < 4999; i++ {
		chain = append(chain, "1", "+")
		deep = append(deep, "1")
	}
	deep = append(deep, "1")
	for i := 0; i < 4999; i++ {
		deep = append(deep, "+")
	}
	assert.Equal(t, 5000, evalRPN(chain))
	assert.Equal(t, 5000, evalRPN(deep))

	// 735: 10^4 asteroids, the last one destroys the rest
	asteroids := make([]int, 0, 10000)
	for i := 0; i < 9999; i++ {
		asteroids = append(asteroids, 1+i%999)
	}
	asteroids = append(asteroids, -1000)
	assert.Equal(t, []int{-1000}, asteroidCollision(asteroids))

	// 1209 at n = 10^5, k = 10^4: no run reaches k; the rescan version
	// takes 3 s here under -race, so it runs this shape with k = 100
	var sb strings.Builder
	for sb.Len() < 100000 {
		sb.WriteString(strings.Repeat("a", 9999) + "b")
	}
	noRun := sb.String()
	assert.Equal(t, noRun, removeDuplicates(noRun, 10000))
	sb.Reset()
	for sb.Len() < 100000 {
		sb.WriteString(strings.Repeat("a", 99) + "b")
	}
	assert.Equal(t, sb.String(), removeDuplicatesRescan(sb.String(), 100))

	// 1209: a palindrome with no adjacent pair cascades to nothing with k = 2
	half := strings.Repeat("ab", 25000)
	pal := half + reverse(half)
	assert.Equal(t, "", removeDuplicates(pal, 2))
	assert.Equal(t, "", removeDuplicatesRescan(pal, 2))
	runs := strings.Repeat("a", 100000)
	assert.Equal(t, "", removeDuplicates(runs, 10000))
	assert.Equal(t, "", removeDuplicatesRescan(runs, 10000))

	// 394: the output limit, 10^5, from 11 characters
	assert.Equal(t, strings.Repeat("a", 90000), decodeString("300[300[a]]"))
	assert.Equal(t, strings.Repeat("ab", 256), decodeString("2[2[2[2[2[2[2[2[ab]]]]]]]]"))
}

func reverse(s string) string {
	b := []byte(s)
	for i, j := 0, len(b)-1; i < j; i, j = i+1, j-1 {
		b[i], b[j] = b[j], b[i]
	}
	return string(b)
}
