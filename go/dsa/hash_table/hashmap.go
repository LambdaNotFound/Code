package hashtable

import (
	"strconv"
	"strings"
)

/**
 * 1. Two Sum
 *
 * one-pass, to avoid using same number twice: each number looks up its
 * complement among the numbers before it, then joins them.
 *
 * Time: O(n)
 * Space: O(n)
 */
func twoSum(nums []int, target int) []int {
	complements := make(map[int]int)
	for i, num := range nums {
		if index, found := complements[target-num]; found {
			return []int{index, i}
		}
		complements[num] = i
	}
	return nil
}

/**
 * 383. Ransom Note
 *
 * Return whether ransomNote can be built from magazine's letters, each used
 * once. Count the magazine's letters, then spend one per letter of the note.
 *
 * Time: O(m + n)
 * Space: O(1), at most 26 letters
 */
func canConstruct(ransomNote string, magazine string) bool {
	hashmap := make(map[rune]int)
	for _, val := range magazine {
		hashmap[val] += 1
	}

	for _, val := range ransomNote {
		if hashmap[val] > 0 {
			hashmap[val] -= 1
		} else {
			return false
		}
	}
	return true
}

/**
 * 242. Valid Anagram
 *
 * Return whether t is an anagram of s. Count s's characters, spend them on
 * t's, and check the lengths match, so t can't be a strict subset.
 *
 * Time: O(n)
 * Space: O(1) for lowercase letters, O(k) for k distinct characters
 */
func isAnagram(s string, t string) bool {
	chars := make(map[rune]int)
	for _, v := range s {
		chars[v]++
	}

	for _, v := range t {
		if number, exists := chars[v]; !exists || number == 0 {
			return false
		}
		chars[v]--
	}

	return len(s) == len(t)
}

/*
 * Encode this code into a new string where for each digit d at index i in the original code,
 * “nd” will be appended to the output string, where n is the number of occurrences of d after and including index i.
 * Not a LeetCode problem.
 *
 * Input String: “13612344”
 * Expected Output: “2123161112132414”
 *
 * Count every digit first; each one then writes its count from here on and
 * spends one. A strings.Builder keeps the output linear, where += would copy
 * the string so far on every append.
 *
 * Time: O(n)
 * Space: O(n) for the output
 */
func encode(s string) string {
	charCount := map[rune]int{}
	for _, ch := range s {
		charCount[ch]++
	}

	var result strings.Builder
	for _, ch := range s {
		result.WriteString(strconv.Itoa(charCount[ch]))
		result.WriteRune(ch)
		charCount[ch]--
	}

	return result.String()
}
