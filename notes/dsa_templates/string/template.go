// Package string holds the string techniques that are not windows, tries or
// DP: expanding around palindrome centres, two pointers with a skip,
// digit-by-digit arithmetic, parsing with clamping, in-place run-length
// writing, and sorting by a concatenation order. Strings are indexed as
// bytes; the problems are ASCII. Lines marked SLOT change per problem.
package string

import (
	"math"
	"slices"
	"strconv"
	"strings"
)

// LongestPalindrome returns the longest palindromic substring. A string of
// length n has 2n-1 centres, a character or a gap; expanding from each is
// O(n²) time and O(1) space. 5, 647 (count instead of keep the longest).
func LongestPalindrome(s string) string {
	start, length := 0, 0
	for center := range 2*len(s) - 1 {
		l, r := center/2, (center+1)/2 // l == r for odd lengths
		for l >= 0 && r < len(s) && s[l] == s[r] {
			l--
			r++
		}
		if r-l-1 > length { // SLOT: what to do with each palindrome
			start, length = l+1, r-l-1
		}
	}
	return s[start : start+length]
}

// ValidPalindrome reports whether s reads the same both ways after deleting
// at most one character. At the first mismatch, try skipping either side
// once. 680, 125 (skip non-alphanumerics instead), 1216 (k deletions: DP).
func ValidPalindrome(s string) bool {
	isPal := func(l, r int) bool {
		for ; l < r; l, r = l+1, r-1 {
			if s[l] != s[r] {
				return false
			}
		}
		return true
	}
	for l, r := 0, len(s)-1; l < r; l, r = l+1, r-1 {
		if s[l] != s[r] {
			return isPal(l+1, r) || isPal(l, r-1) // SLOT: the skips allowed
		}
	}
	return true
}

// AddStrings adds two non-negative numbers written as digit strings in the
// given base, from the last digit with a carry, then reverses. 415 (base
// 10), 67 (base 2), 2 and 445 (the same loop over linked lists), 43.
func AddStrings(a, b string, base int) string {
	out := make([]byte, 0, max(len(a), len(b))+1)
	for i, j, carry := len(a)-1, len(b)-1, 0; i >= 0 || j >= 0 || carry > 0; i, j = i-1, j-1 {
		sum := carry
		if i >= 0 {
			sum += int(a[i] - '0')
		}
		if j >= 0 {
			sum += int(b[j] - '0')
		}
		out = append(out, byte('0'+sum%base))
		carry = sum / base
	}
	slices.Reverse(out)
	return string(out)
}

// MyAtoi parses a 32-bit integer the way C's atoi does: skip spaces, read
// one optional sign, read digits until a non-digit, clamp to the int32
// range. Clamping as soon as the value passes MaxInt32 keeps n*10+9 far
// inside int64. 8, 65 (a full number grammar).
func MyAtoi(s string) int {
	i := 0
	for i < len(s) && s[i] == ' ' {
		i++
	}
	sign := 1
	if i < len(s) && (s[i] == '+' || s[i] == '-') {
		if s[i] == '-' {
			sign = -1
		}
		i++
	}
	n := 0
	for ; i < len(s) && s[i] >= '0' && s[i] <= '9'; i++ {
		n = n*10 + int(s[i]-'0')
		if n > math.MaxInt32 {
			if sign == 1 {
				return math.MaxInt32
			}
			return math.MinInt32
		}
	}
	return sign * n
}

// Compress run-length encodes chars in place ("aabccc" → "a2bc3") and
// returns the new length. A read pointer scans each run and a write pointer
// trails it; the encoding is never longer than the run, so writes never
// overtake reads. 443, 26 and 27 (the same read/write pointers).
func Compress(chars []byte) int {
	write := 0
	for read := 0; read < len(chars); {
		ch, start := chars[read], read
		for read < len(chars) && chars[read] == ch {
			read++
		}
		chars[write] = ch
		write++
		if run := read - start; run > 1 { // SLOT: what a run writes
			write += copy(chars[write:], strconv.Itoa(run))
		}
	}
	return write
}

// LargestNumber arranges non-negative integers into the largest number. a
// goes before b exactly when a+b > b+a as strings, and that order is
// transitive, so a sort with it is correct. 179, 2023.
func LargestNumber(nums []int) string {
	strs := make([]string, len(nums))
	for i, n := range nums {
		strs[i] = strconv.Itoa(n)
	}
	slices.SortFunc(strs, func(a, b string) int {
		return strings.Compare(b+a, a+b) // SLOT: the pairwise order
	})
	if strs[0] == "0" {
		return "0" // all zeros
	}
	return strings.Join(strs, "")
}
