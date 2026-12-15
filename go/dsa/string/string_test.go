package string

import (
	"math"
	"math/big"
	"math/rand"
	"sort"
	"strconv"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_addBinary(t *testing.T) {
	tests := []struct {
		name     string
		a, b     string
		expected string
	}{
		{"leetcode_1", "11", "1", "100"},
		{"leetcode_2", "1010", "1011", "10101"},
		{"both_zero", "0", "0", "0"},
		{"one_empty_bit", "1", "0", "1"},
		{"carry_chain", "111", "1", "1000"},
		{"different_lengths", "1", "111", "1000"},
		{"sum3_case", "11", "11", "110"}, // bit-1: 1+1+carry(1)=3 → triggers case 3
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, addBinary(tt.a, tt.b))
		})
	}
}

// sortAnagramGroups sorts each inner slice and the outer slice so that
// groupAnagrams output can be compared deterministically.
func sortAnagramGroups(groups [][]string) [][]string {
	for _, g := range groups {
		sort.Strings(g)
	}
	sort.Slice(groups, func(i, j int) bool {
		if len(groups[i]) != len(groups[j]) {
			return len(groups[i]) < len(groups[j])
		}
		return groups[i][0] < groups[j][0]
	})
	return groups
}

func Test_groupAnagrams(t *testing.T) {
	tests := []struct {
		name     string
		strs     []string
		expected [][]string
	}{
		{
			"leetcode_1",
			[]string{"eat", "tea", "tan", "ate", "nat", "bat"},
			[][]string{{"bat"}, {"nat", "tan"}, {"ate", "eat", "tea"}},
		},
		{
			"single_empty",
			[]string{""},
			[][]string{{""}},
		},
		{
			"single_char",
			[]string{"a"},
			[][]string{{"a"}},
		},
		{
			"all_same",
			[]string{"ab", "ba", "ab"},
			[][]string{{"ab", "ab", "ba"}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := sortAnagramGroups(groupAnagrams(tt.strs))
			want := sortAnagramGroups(tt.expected)
			assert.Equal(t, want, got)
		})
	}
}

func Test_validPalindrome(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected bool
	}{
		{"leetcode_1", "aba", true},
		{"leetcode_2", "abca", true},
		{"leetcode_3", "abc", false},
		{"single", "a", true},
		{"already_palindrome", "racecar", true},
		{"one_delete_mid", "abcbba", true},
		{"delete_first", "xabcba", true},
		{"delete_right_side", "abcbxa", true},
		{"needs_two", "abcxyba", false},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, validPalindrome(tt.s))
		})
	}
}

func Test_longestPalindrome(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected int
	}{
		{"leetcode_1", "abccccdd", 7},
		{"leetcode_2", "a", 1},
		{"all_same", "aaaa", 4},
		{"two_chars", "ab", 1},
		{"mixed_case", "Aa", 1},
		{"odd_counts", "aaabbbc", 5},
		{"odd_all", "abc", 1},
		{"even_plus_one", "aabbcc", 6},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, longestPalindrome(tt.s), "longestPalindrome")
			assert.Equal(t, tt.expected, longestPalindromeAlt(tt.s), "longestPalindromeAlt")
		})
	}
}

func Test_longestCommonPrefix(t *testing.T) {
	tests := []struct {
		name     string
		strs     []string
		expected string
	}{
		{"leetcode_1", []string{"flower", "flow", "flight"}, "fl"},
		{"leetcode_2", []string{"dog", "racecar", "car"}, ""},
		{"all_same", []string{"abc", "abc", "abc"}, "abc"},
		{"single_string", []string{"hello"}, "hello"},
		{"empty_prefix", []string{"a", "b"}, ""},
		{"one_empty", []string{"", "abc"}, ""},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, longestCommonPrefix(tt.strs))
		})
	}
}

func Test_largestNumber(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected string
	}{
		{"leetcode_1", []int{10, 2}, "210"},
		{"leetcode_2", []int{3, 30, 34, 5, 9}, "9534330"},
		{"all_zeros", []int{0, 0}, "0"},
		{"single", []int{1}, "1"},
		{"same_values", []int{1, 1, 1}, "111"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, largestNumber(tt.nums))
		})
	}
}

func Test_removeDuplicates(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected string
	}{
		{"leetcode_1", "abbaca", "ca"},
		{"no_duplicates", "abc", "abc"},
		{"all_duplicates", "aabbcc", ""},
		{"cascade", "aabaa", "b"},
		{"single", "a", "a"},
		{"leetcode_2", "azxxzy", "ay"},
		{"odd_run", "aaa", "a"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, removeDuplicates(tt.s))
		})
	}
}

func Test_isPalindrome(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected bool
	}{
		{"leetcode_example1", "A man, a plan, a canal: Panama", true},
		{"leetcode_example2", "race a car", false},
		{"single_char", "a", true},
		{"leetcode_example3", " ", true},
		{"spaces_only", "   ", true},
		{"digits_palindrome", "12321", true},
		{"mixed_alphanumeric", "0P", false},
		{"uppercase_lowercase", "AbBa", true},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, isPalindrome(tt.s))
			assert.Equal(t, tt.expected, isPalindromeTwoPointers(tt.s))
		})
	}
}

func Test_isValidPalindrome(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		k        int
		expected bool
	}{
		{"leetcode_1", "abcdeca", 2, true},
		{"leetcode_2", "abbababa", 1, true},
		{"k1_one_delete", "abca", 1, true},
		{"k1_not_fixable", "abcd", 1, false},
		{"k2_two_deletes", "abcda", 2, true},
		{"k_eq_len_always_true", "xyz", 3, true},
		{"k_one_short", "xyz", 1, false},
		{"already_palindrome", "aba", 1, true},
		{"single_char", "a", 1, true},
		{"two_chars_diff_k1", "ab", 1, true},
		{"long_palindrome", "abcddcba", 1, true},
		{"long_not_fixable", "abcdefgh", 2, false},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, isValidPalindrome(tt.s, tt.k))
		})
	}
}

func Test_romanToInt(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected int
	}{
		{"III", "III", 3},
		{"LVIII", "LVIII", 58},
		{"MCMXCIV", "MCMXCIV", 1994},
		{"IV", "IV", 4},
		{"IX", "IX", 9},
		{"XL", "XL", 40},
		{"XC", "XC", 90},
		{"CD", "CD", 400},
		{"CM", "CM", 900},
		{"single_M", "M", 1000},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, romanToInt(tt.s))
		})
	}
}

func Test_myAtoi(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected int
	}{
		{"leetcode_1", "42", 42},
		{"leetcode_2", " -042", -42},
		{"leetcode_3", "1337c0d3", 1337},
		{"leetcode_4", "0-1", 0},
		{"leetcode_5", "words and 987", 0},
		{"plus_sign", "+100", 100},
		{"empty_string", "", 0},
		{"only_spaces", "   ", 0},
		{"int32_max_overflow", "9999999999", 2147483647},
		{"int32_min_overflow", "-9999999999", -2147483648},
		{"int32_max_exact", "2147483647", 2147483647},
		{"int32_min_exact", "-2147483648", -2147483648},
		{"int32_max_plus_one", "2147483648", 2147483647},
		{"int32_min_minus_one", "-2147483649", -2147483648},
		{"leading_zeros", "007", 7},
		{"non_digit_stops_parse", "42abc", 42},
		// a space after the start ends the number
		{"space_between_digits", "1 2", 1},
		{"space_after_sign", "- 1", 0},
		{"space_after_zero", "  +0 123", 0},
		{"two_signs", "+-12", 0},
		{"decimal_point", "3.14159", 3},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, myAtoi(tt.s))
		})
	}
}

func Test_compress(t *testing.T) {
	tests := []struct {
		name    string
		chars   []byte
		wantLen int
		wantOut []byte
	}{
		{
			name:    "multi_char_groups",
			chars:   []byte{'a', 'a', 'b', 'b', 'c', 'c', 'c'},
			wantLen: 6,
			wantOut: []byte{'a', '2', 'b', '2', 'c', '3'},
		},
		{
			name:    "single_chars_no_count",
			chars:   []byte{'a'},
			wantLen: 1,
			wantOut: []byte{'a'},
		},
		{
			name:    "long_run_multi_digit_count",
			chars:   []byte{'a', 'b', 'b', 'b', 'b', 'b', 'b', 'b', 'b', 'b', 'b', 'b', 'b'},
			wantLen: 4,
			wantOut: []byte{'a', 'b', '1', '2'},
		},
		{
			name:    "all_unique",
			chars:   []byte{'a', 'b', 'c'},
			wantLen: 3,
			wantOut: []byte{'a', 'b', 'c'},
		},
		{
			name:    "two_char_run",
			chars:   []byte{'x', 'x'},
			wantLen: 2,
			wantOut: []byte{'x', '2'},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			length := compress(tt.chars)
			assert.Equal(t, tt.wantLen, length)
			assert.Equal(t, tt.wantOut, tt.chars[:length])
		})
	}
}

func Test_addStrings(t *testing.T) {
	tests := []struct {
		name     string
		num1     string
		num2     string
		expected string
	}{
		{
			name:     "leetcode_example_1",
			num1:     "11",
			num2:     "123",
			expected: "134",
		},
		{
			name:     "leetcode_example_2",
			num1:     "456",
			num2:     "77",
			expected: "533",
		},
		{
			name:     "carry_propagation",
			num1:     "999",
			num2:     "1",
			expected: "1000",
		},
		{
			name:     "zeros",
			num1:     "0",
			num2:     "0",
			expected: "0",
		},
		{
			name:     "different_lengths",
			num1:     "1",
			num2:     "9999",
			expected: "10000",
		},
		{
			name:     "single_digits_no_carry",
			num1:     "3",
			num2:     "4",
			expected: "7",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, addStrings(tt.num1, tt.num2))
		})
	}
}

// ---- brute-force oracles ----

// atoiByRules follows LeetCode's steps one at a time, with a big.Int, so
// it needs no early clamp.
func atoiByRules(s string) int {
	i := 0
	for i < len(s) && s[i] == ' ' {
		i++
	}
	start := i
	if i < len(s) && (s[i] == '+' || s[i] == '-') {
		i++
	}
	for i < len(s) && s[i] >= '0' && s[i] <= '9' {
		i++
	}
	v, ok := new(big.Int).SetString(s[start:i], 10)
	if !ok { // no digits
		return 0
	}
	if v.Cmp(big.NewInt(math.MaxInt32)) > 0 {
		return math.MaxInt32
	}
	if v.Cmp(big.NewInt(math.MinInt32)) < 0 {
		return math.MinInt32
	}
	return int(v.Int64())
}

func bigSum(a, b string, base int) string {
	x, _ := new(big.Int).SetString(a, base)
	y, _ := new(big.Int).SetString(b, base)
	return x.Add(x, y).Text(base)
}

func intToRoman(n int) string {
	vals := []int{1000, 900, 500, 400, 100, 90, 50, 40, 10, 9, 5, 4, 1}
	syms := []string{"M", "CM", "D", "CD", "C", "XC", "L", "XL", "X", "IX", "V", "IV", "I"}
	var sb strings.Builder
	for i, v := range vals {
		for n >= v {
			sb.WriteString(syms[i])
			n -= v
		}
	}
	return sb.String()
}

func isPal(s string) bool {
	for i, j := 0, len(s)-1; i < j; i, j = i+1, j-1 {
		if s[i] != s[j] {
			return false
		}
	}
	return true
}

// minDeletionsBrute tries every subset of positions to delete.
func minDeletionsBrute(s string) int {
	best := len(s)
	for mask := 0; mask < 1<<len(s); mask++ {
		var kept []byte
		for i := 0; i < len(s); i++ {
			if mask>>i&1 == 0 {
				kept = append(kept, s[i])
			}
		}
		if isPal(string(kept)) {
			best = min(best, len(s)-len(kept))
		}
	}
	return best
}

// minDeletionsByLCS: the letters kept form the longest palindromic
// subsequence, which is the longest common subsequence of s and its
// reverse.
func minDeletionsByLCS(s string) int {
	n := len(s)
	rev := reverse(s)
	dp := make([][]int, n+1)
	for i := range dp {
		dp[i] = make([]int, n+1)
	}
	for i := 1; i <= n; i++ {
		for j := 1; j <= n; j++ {
			if s[i-1] == rev[j-1] {
				dp[i][j] = dp[i-1][j-1] + 1
			} else {
				dp[i][j] = max(dp[i-1][j], dp[i][j-1])
			}
		}
	}
	return n - dp[n][n]
}

func reverse(s string) string {
	b := []byte(s)
	for i, j := 0, len(b)-1; i < j; i, j = i+1, j-1 {
		b[i], b[j] = b[j], b[i]
	}
	return string(b)
}

// largestByPermutations tries every order.
func largestByPermutations(nums []int) string {
	strs := make([]string, len(nums))
	for i, v := range nums {
		strs[i] = strconv.Itoa(v)
	}
	best := ""
	var permute func(k int)
	permute = func(k int) {
		if k == len(strs) {
			best = max(best, strings.Join(strs, "")) // equal lengths compare as numbers
			return
		}
		for i := k; i < len(strs); i++ {
			strs[k], strs[i] = strs[i], strs[k]
			permute(k + 1)
			strs[k], strs[i] = strs[i], strs[k]
		}
	}
	permute(0)
	if strings.Trim(best, "0") == "" {
		return "0"
	}
	return best
}

// runLength encodes each run as the character and, past 1, its length.
func runLength(chars []byte) string {
	var sb strings.Builder
	for i := 0; i < len(chars); {
		j := i
		for j < len(chars) && chars[j] == chars[i] {
			j++
		}
		sb.WriteByte(chars[i])
		if j-i > 1 {
			sb.WriteString(strconv.Itoa(j - i))
		}
		i = j
	}
	return sb.String()
}

func randString(r *rand.Rand, alphabet string, minLen, maxLen int) string {
	b := make([]byte, minLen+r.Intn(maxLen-minLen+1))
	for i := range b {
		b[i] = alphabet[r.Intn(len(alphabet))]
	}
	return string(b)
}

func Test_string_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	for it := 0; it < 2000; it++ {
		// 8: LeetCode's alphabet, plus runs of digits long enough to clamp
		s := randString(r, " +-.0123456789a", 0, 14)
		if r.Intn(4) == 0 {
			s = randString(r, " +-", 0, 3) + randString(r, "0123456789", 9, 12)
		}
		assert.Equal(t, atoiByRules(s), myAtoi(s), "8 %q", s)

		// 67, 415
		a, b := "1"+randString(r, "01", 0, 30), "1"+randString(r, "01", 0, 30)
		if r.Intn(5) == 0 {
			a = "0"
		}
		assert.Equal(t, bigSum(a, b, 2), addBinary(a, b), "67 %s %s", a, b)
		c, d := randString(r, "123456789", 1, 1)+randString(r, "0123456789", 0, 25), randString(r, "0123456789", 1, 1)
		assert.Equal(t, bigSum(c, d, 10), addStrings(c, d), "415 %s %s", c, d)
		assert.Equal(t, bigSum(c, d, 10), addStrings(d, c), "415 %s %s", d, c)

		// 409: the even part of every count, plus 1 if any count is odd
		p := randString(r, "aAbBc", 1, 15)
		want, odd := 0, 0
		for _, ch := range "aAbBc" {
			n := strings.Count(p, string(ch))
			want += n / 2 * 2
			odd |= n % 2
		}
		assert.Equal(t, want+odd, longestPalindrome(p), "409 %q", p)
		assert.Equal(t, want+odd, longestPalindromeAlt(p), "409 alt %q", p)

		// 125
		q := randString(r, "aAbB1 ,:", 1, 12)
		var kept []byte
		for _, ch := range []byte(strings.ToLower(q)) {
			if ch >= 'a' && ch <= 'z' || ch >= '0' && ch <= '9' {
				kept = append(kept, ch)
			}
		}
		assert.Equal(t, isPal(string(kept)), isPalindrome(q), "125 %q", q)
		assert.Equal(t, isPal(string(kept)), isPalindromeTwoPointers(q), "125 two pointers %q", q)

		// 680, 1216
		v := randString(r, "abc", 1, 12)
		minDel := minDeletionsBrute(v)
		assert.Equal(t, minDel <= 1, validPalindrome(v), "680 %q", v)
		k := 1 + r.Intn(4)
		assert.Equal(t, minDel <= k, isValidPalindrome(v, k), "1216 %q k=%d", v, k)

		// 14: the longest prefix every string starts with
		strs := make([]string, 1+r.Intn(4))
		for i := range strs {
			strs[i] = randString(r, "ab", 0, 5)
		}
		lcp := strs[0]
		for len(lcp) > 0 && !allHavePrefix(strs, lcp) {
			lcp = lcp[:len(lcp)-1]
		}
		assert.Equal(t, lcp, longestCommonPrefix(strs), "14 %q", strs)

		// 179
		nums := make([]int, 1+r.Intn(5))
		for i := range nums {
			nums[i] = []int{0, 1, 3, 30, 34, 5, 9, 10, 100, 121, 12, 1000000000}[r.Intn(12)]
		}
		assert.Equal(t, largestByPermutations(nums), largestNumber(nums), "179 %v", nums)

		// 1047
		e := randString(r, "ab", 1, 14)
		pairs := strings.NewReplacer("aa", "", "bb", "")
		want1047 := e
		for next := pairs.Replace(want1047); next != want1047; next = pairs.Replace(want1047) {
			want1047 = next
		}
		assert.Equal(t, want1047, removeDuplicates(e), "1047 %q", e)

		// 443
		chars := []byte(randString(r, "ab", 1, 30))
		want443 := runLength(chars)
		n := compress(chars)
		assert.Equal(t, want443, string(chars[:n]), "443")
	}

	// 13: every numeral LeetCode allows
	for n := 1; n <= 3999; n++ {
		assert.Equal(t, n, romanToInt(intToRoman(n)), "13 %s", intToRoman(n))
	}
}

func allHavePrefix(strs []string, prefix string) bool {
	for _, s := range strs {
		if !strings.HasPrefix(s, prefix) {
			return false
		}
	}
	return true
}

func Test_string_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(2))

	// 67 and 415 at 10^4 digits
	a, b := "1"+randString(r, "01", 9999, 9999), "1"+randString(r, "01", 9999, 9999)
	assert.Equal(t, bigSum(a, b, 2), addBinary(a, b))
	assert.Equal(t, "1"+strings.Repeat("0", 10000), addBinary(strings.Repeat("1", 10000), "1"))
	c := "9" + randString(r, "0123456789", 9999, 9999)
	assert.Equal(t, bigSum(c, c, 10), addStrings(c, c))
	assert.Equal(t, "1"+strings.Repeat("0", 10000), addStrings(strings.Repeat("9", 10000), "1"))

	// 409 at 2000
	for _, f := range []func(string) int{longestPalindrome, longestPalindromeAlt} {
		assert.Equal(t, 2000, f(strings.Repeat("ab", 1000)))
		assert.Equal(t, 1997, f(strings.Repeat("ab", 999)+"cd")) // 998 + 998 + 1
	}

	// 49: 10^4 strings of 100 letters, in 3 anagram groups
	strs := make([]string, 10000)
	for i := range strs {
		strs[i] = strings.Repeat("abc"[i%3:i%3+1]+"xyz", 25)
	}
	groups := groupAnagrams(strs)
	assert.Len(t, groups, 3)

	// 125 at 2·10^5
	half := randString(r, "abc,: 1", 100000, 100000)
	assert.True(t, isPalindrome(half+reverse(half)))
	assert.False(t, isPalindrome(half+"x"+reverse(half)+"y"))
	assert.True(t, isPalindromeTwoPointers(half+reverse(half)))
	assert.False(t, isPalindromeTwoPointers(half+"x"+reverse(half)+"y"))

	// 680 at 10^5: p is a palindrome; one extra letter on either side of
	// the first mismatch is fixable, extra letters at both ends are not
	m := strings.Repeat("a", 49999)
	p := m + "b" + m
	assert.True(t, validPalindrome(p[:1]+"c"+p[1:]))
	assert.True(t, validPalindrome(p[:len(p)-1]+"c"+p[len(p)-1:]))
	assert.False(t, validPalindrome("x"+p[2:]+"y"))

	// 1216 at 1000, either side of the answer, checked against the LCS method
	s1216 := randString(r, "abcdefghijklmnopqrstuvwxyz", 1000, 1000)
	need := minDeletionsByLCS(s1216)
	assert.False(t, isValidPalindrome(s1216, need-1))
	assert.True(t, isValidPalindrome(s1216, need))

	// 14: 200 strings of 200 letters sharing 199
	common := strings.Repeat("q", 199)
	prefixed := make([]string, 200)
	for i := range prefixed {
		prefixed[i] = common + string(rune('a'+i%26))
	}
	assert.Equal(t, common, longestCommonPrefix(prefixed))

	// 179 at 100 numbers
	nums := make([]int, 100)
	for i := range nums {
		nums[i] = []int{9, 0}[i%2]
	}
	assert.Equal(t, strings.Repeat("9", 50)+strings.Repeat("0", 50), largestNumber(nums))

	// 1047 at 10^5: a palindrome with no adjacent pair cascades to nothing
	ab := strings.Repeat("ab", 25000)
	assert.Equal(t, "", removeDuplicates(ab+reverse(ab)))

	// 443 at 2000
	chars := []byte(strings.Repeat("a", 1000) + strings.Repeat("b", 999) + "c")
	n := compress(chars)
	assert.Equal(t, "a1000b999c", string(chars[:n]))
}
