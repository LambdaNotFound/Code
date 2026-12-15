package string

import (
	"math"
	"slices"
	"sort"
	"strconv"
	"strings"
	"unicode"
)

/**
 *           Unicode code point
 *           |
 *    for i, rune := range string {
 *        |
 *        byte index
 *
 *    rune is just an alias for int32, and a single-quoted literal like '0' is a rune constant
 *
 *    for i := 0; i < len(string); i++ {
 *        byte := string[i]
 *
 *    num, op := 0, byte('+')  byte
 *    num, op := 0, '+'        rune literals
 *    num, op := 0, "+"        string
 *
 *    Single quotes → a rune literal: exactly one Unicode code point
 *    Double quotes → a string literal (interpreted): a sequence of zero or more characters, type string (a read-only sequence of bytes, UTF-8 encoded)
 */

/**
 * 8. String to Integer (atoi)
 *
 * Convert s to a 32-bit signed integer the way C's atoi does: skip
 * leading spaces, read an optional sign, then read digits up to the first
 * non-digit, clamping the result to [-2^31, 2^31 - 1].
 *
 * One pass in that order. The clamp is checked after every digit, so the
 * value never grows far past 2^31 and Go's int holds it.
 *
 * Time: O(n)
 * Space: O(1)
 */
func myAtoi(s string) int {
	s = strings.TrimLeft(s, " ") // only leading spaces: a later one ends the number
	multiplier := 1
	if len(s) == 0 {
		return 0
	} else if s[0] == '-' {
		multiplier = -1
		s = s[1:]
	} else if s[0] == '+' {
		s = s[1:]
	}

	res := 0
	for i, r := range s {
		if r >= '0' && r <= '9' { // unicode.IsDigit(r)
			num := s[i] - '0'
			res = res*10 + int(num)

			if multiplier*res > math.MaxInt32 {
				return math.MaxInt32
			}
			if multiplier*res < math.MinInt32 {
				return math.MinInt32
			}
		} else {
			break
		}
	}
	return multiplier * res
}

/**
 * 67. Add Binary
 *
 * Return the sum of two binary strings as a binary string.
 *
 * Add from the last digit of each, as by hand: digit + digit + carry
 * gives the result digit (sum % 2) and the next carry (sum / 2). Digits
 * are written least significant first, then reversed once.
 *
 * Time: O(m + n)
 * Space: O(m + n)
 */
func addBinary(a string, b string) string {
	i, j := len(a)-1, len(b)-1
	out := make([]byte, 0, max(len(a), len(b))+1)
	carry := 0
	for i >= 0 || j >= 0 || carry > 0 {
		sum := carry
		if i >= 0 {
			sum += int(a[i] - '0')
			i--
		}
		if j >= 0 {
			sum += int(b[j] - '0')
			j--
		}
		out = append(out, byte('0'+sum%2))
		carry = sum / 2
	}

	slices.Reverse(out)
	return string(out)
}

/**
 * 409. Longest Palindrome
 *
 * Given a string s which consists of lowercase or uppercase letters,
 * return the length of the longest palindrome that can be built with
 * those letters.
 *
 * A palindrome uses letters in pairs, one on each side, plus at most one
 * unpaired letter in the middle. So take the even part of every count,
 * and add 1 if any count is odd.
 *
 * Time: O(n)
 * Space: O(1), at most 52 distinct letters
 */
func longestPalindrome(s string) int {
	freqMap := make(map[byte]int)
	for i := range s {
		freqMap[s[i]]++
	}

	res, hasOdd := 0, false
	for _, v := range freqMap {
		res += v - (v % 2) // take even part: v if even, v-1 if odd
		if v%2 == 1 {
			hasOdd = true // at least one odd freq char exists
		}
	}

	// place one odd char in the center
	if hasOdd {
		res++
	}

	return res
}

// longestPalindromeAlt pairs letters as they arrive: a letter's second copy
// completes a pair worth 2 and leaves the map, so the letters still in it
// at the end are unpaired, and one of them can sit in the middle.
// Time: O(n)
// Space: O(1)
func longestPalindromeAlt(s string) int {
	res := 0
	charMap := make(map[rune]int)
	for _, val := range s {
		charMap[val] += 1
		count := charMap[val]
		if count == 2 {
			res += 2
			delete(charMap, val)
		}
	}

	if len(charMap) != 0 {
		res += 1
	}
	return res
}

/**
 * 49. Group Anagrams
 *
 * Group the strings that are anagrams of each other.
 *
 * Anagrams sort to the same string, so the sorted string keys the group.
 *
 * Time: O(n·k log k) for n strings of length up to k
 * Space: O(n·k)
 */
func groupAnagrams(strs []string) [][]string {
	sortRunes := func(s string) string { // sortBytes = func(s string) string {
		runes := []rune(s)
		sort.Slice(runes, func(i, j int) bool {
			return runes[i] < runes[j]
		})
		return string(runes)
	}

	anagramsMap := make(map[string][]string)
	for _, str := range strs {
		key := sortRunes(str)
		anagramsMap[key] = append(anagramsMap[key], str)
	}

	res := make([][]string, 0)
	for _, anagrams := range anagramsMap {
		res = append(res, anagrams)
	}
	return res
}

/**
 * 125. Valid Palindrome
 *
 * Return whether s reads the same both ways once lowercased and stripped
 * of everything but letters and digits.
 *
 * Build that cleaned string, then compare it from both ends inward.
 *
 * Time: O(n)
 * Space: O(n) for the cleaned copy
 */
func isPalindrome(s string) bool {
	var cleaned strings.Builder
	for _, char := range strings.ToLower(s) {
		if unicode.IsLetter(char) || unicode.IsDigit(char) {
			cleaned.WriteRune(char)
		}
	}
	cleanedStr := cleaned.String()

	for i, j := 0, len(cleanedStr)-1; i < j; i, j = i+1, j-1 {
		if cleanedStr[i] != cleanedStr[j] {
			return false
		}
	}
	return true
}

// isPalindromeTwoPointers skips the copy: a pointer from each end steps
// over anything that isn't a letter or digit, and the two characters it
// stops on must match, ignoring case. LeetCode's s is printable ASCII, so
// each byte is a character. Moved from go/dsa/two_pointers.
// Time: O(n)
// Space: O(1)
func isPalindromeTwoPointers(s string) bool {
	isAlnum := func(c byte) bool {
		return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
	}
	toLower := func(c byte) byte {
		if c >= 'A' && c <= 'Z' {
			return c + 'a' - 'A'
		}
		return c
	}

	for left, right := 0, len(s)-1; left < right; {
		if isAlnum(s[left]) && isAlnum(s[right]) {
			if toLower(s[left]) != toLower(s[right]) {
				return false
			}
			left++
			right--
		} else if !isAlnum(s[left]) {
			left++
		} else {
			right--
		}
	}
	return true
}

/**
 * 680. Valid Palindrome II
 *
 * Given a string s, return true if the s can be palindrome after
 * deleting at most one character from it.
 *
 * Match from both ends. The pairs before the first mismatch match
 * whatever is deleted, and at the mismatch one of the two characters has
 * to go: s is valid if s[l+1..r] or s[l..r-1] is a palindrome.
 *
 * Time: O(n)
 * Space: O(1)
 */
func validPalindrome(s string) bool {
	isValid := func(t string) bool {
		for i, j := 0, len(t)-1; i < j; {
			if t[i] != t[j] {
				return false
			}
			i++
			j--
		}
		return true
	}

	for i, j := 0, len(s)-1; i < j; {
		if s[i] != s[j] {
			return isValid(s[i+1:j+1]) || isValid(s[i:j])
		}
		i++
		j--
	}
	return true
}

/**
 * 1216. Valid Palindrome III
 *
 * Return whether s can become a palindrome by deleting at most k
 * characters.
 *
 * dp[l][r] is the fewest deletions that make s[l..r] a palindrome. Equal
 * ends cost what the inside costs, dp[l+1][r-1]; otherwise one end goes,
 * 1 + min(dp[l+1][r], dp[l][r-1]). Filling l from the right needs only
 * row l+1 (prev) and row l (cur). Entries left of the diagonal are never
 * written and stay 0, the cost of an empty or one-letter string.
 *
 * Time: O(n²)
 * Space: O(n)
 */
func isValidPalindrome(s string, k int) bool {
	n := len(s)
	prev, cur := make([]int, n), make([]int, n) // rows l+1 and l
	for l := n - 2; l >= 0; l-- {
		for r := l + 1; r < n; r++ {
			if s[l] == s[r] {
				cur[r] = prev[r-1]
			} else {
				cur[r] = 1 + min(prev[r], cur[r-1])
			}
		}
		prev, cur = cur, prev
	}
	return prev[n-1] <= k
}

/**
 * 14. Longest Common Prefix
 *
 * Return the longest prefix shared by every string in strs.
 *
 * Vertical scan: compare each position of strs[0] with the same position
 * of every other string. The first mismatch, or the end of any string,
 * ends the prefix.
 *
 * Time: O(S), S the total length of the strings
 * Space: O(1)
 */
func longestCommonPrefix(strs []string) string {
	for pos := 0; pos < len(strs[0]); pos++ {
		ch := strs[0][pos]
		for _, str := range strs[1:] {
			if pos >= len(str) || str[pos] != ch {
				return strs[0][:pos]
			}
		}
	}
	return strs[0]
}

/**
 * 179. Largest Number
 *
 * Arrange non-negative integers so that their concatenation is the
 * largest number, and return it as a string.
 *
 * Sort the numbers as strings, a before b when a+b > b+a. That order is
 * transitive, and in it no swap of neighbours makes the concatenation
 * larger. If the first is "0", all are zero, and the answer is "0", not
 * "00...".
 *
 * Time: O(n log n · L), L the most digits in a number
 * Space: O(n·L)
 */
func largestNumber(nums []int) string {
	strs := make([]string, len(nums))
	for i, num := range nums {
		strs[i] = strconv.Itoa(num)
	}

	sort.Slice(strs, func(i, j int) bool {
		return strs[i]+strs[j] > strs[j]+strs[i]
	})

	// edge case: all zeros
	if strs[0] == "0" {
		return "0"
	}

	return strings.Join(strs, "")
}

/**
 * 1047. Remove All Adjacent Duplicates In String
 *
 * Repeatedly remove two adjacent equal letters until none are left, and
 * return the result.
 *
 * Keep the letters that survive so far on a stack. A letter equal to the
 * top cancels it; any other letter is pushed. Removing a pair lets its
 * neighbours meet, as the new top then meets the next letter.
 *
 * Time: O(n)
 * Space: O(n)
 */
func removeDuplicates(s string) string {
	stack := []byte{}
	for i := 0; i < len(s); i++ {
		if n := len(stack); n > 0 && stack[n-1] == s[i] {
			stack = stack[:n-1]
		} else {
			stack = append(stack, s[i])
		}
	}
	return string(stack)
}

/**
 * 13. Roman to Integer
 *
 * Convert a Roman numeral to an integer.
 *
 * Add each symbol's value, except that a symbol smaller than the one
 * after it is subtracted, as the I in IV and the C in CM are.
 *
 * Time: O(n)
 * Space: O(1)
 */
func romanToInt(s string) int {
	toInt := map[byte]int{
		'I': 1,
		'V': 5,
		'X': 10,
		'L': 50,
		'C': 100,
		'D': 500,
		'M': 1000,
	}

	res := 0
	for i := range s {
		if i+1 < len(s) && toInt[s[i]] < toInt[s[i+1]] {
			res -= toInt[s[i]]
		} else {
			res += toInt[s[i]]
		}
	}

	return res
}

/**
 * 443. String Compression
 *
 * Compress chars in place: each run of a repeated character becomes the
 * character, followed by the run's length if it is more than 1. Return
 * the new length.
 *
 * Input: chars = ["a","a","b","b","c","c","c"]
 * Output: 6, chars = ["a","2","b","2","c","3"]
 *
 * Input: chars = ["a","b","b","b","b","b","b","b","b","b","b","b","b"]
 * Output: 4, chars = ["a","b","1","2"]
 *
 * right scans to the end of each run and left writes its compressed form.
 * A run of c characters writes 1 + (digits of c, if c > 1) <= c of them,
 * so left never passes right.
 *
 * Time: O(n)
 * Space: O(1)
 */
func compress(chars []byte) int {
	left, right := 0, 0
	for right < len(chars) {
		ch := chars[right]
		count := 0
		for right < len(chars) && chars[right] == ch {
			right++
			count++
		}

		chars[left] = ch
		left++
		if count > 1 {
			num := strconv.Itoa(count)
			for i := range num {
				chars[left] = num[i]
				left++
			}
		}
	}

	return left
}

/**
 * 415. Add Strings
 *
 * Return the sum of two non-negative integers given as decimal strings,
 * without converting them to integers.
 *
 * Add from the last digit of each, as by hand: digit + digit + carry
 * gives the result digit (sum % 10) and the next carry (sum / 10). Digits
 * are written least significant first, then reversed once.
 *
 * Time: O(m + n)
 * Space: O(m + n)
 */
func addStrings(num1 string, num2 string) string {
	m, n := len(num1)-1, len(num2)-1
	var sb strings.Builder
	carry := 0
	for m >= 0 || n >= 0 || carry > 0 {
		d1, d2 := 0, 0
		if m >= 0 {
			d1 = int(num1[m] - '0')
			m--
		}
		if n >= 0 {
			d2 = int(num2[n] - '0')
			n--
		}
		sum := d1 + d2 + carry
		carry = sum / 10
		sb.WriteByte(byte('0' + sum%10))
	}

	b := []byte(sb.String())
	slices.Reverse(b)
	return string(b)
}
