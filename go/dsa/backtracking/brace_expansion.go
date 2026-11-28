package backtracking

import "slices"

/**
 * 1087. Brace Expansion
 *
 * If s = "a{b,c}", the first position must be 'a',
 *     but the second position can be either 'b' or 'c'. This produces the words ["ab", "ac"]
 * If s = "{a,b}c{d,e}", you can form: ["acd", "ace", "bcd", "bce"]
 *
 */

/*
Time complexity: O(P × k)

Phase	Cost	Reason
Parsing	O(|s|)	Single pass; sorting each group's options is O(|s| log |s|) at worst
Backtracking	O(P × k)	P words, each built character-by-character over k positions

No final sort: every word has the same length k, and each position's options are sorted,
so the DFS emits words in lexicographic order already — position 0's smallest option first,
then position 1's, and so on. That drops the O(P × k × log P) sort that used to dominate.

Space complexity: O(P × k)

candidates: O(|s|) — the flat list of options
word buffer: O(k) — reused in-place via the closure
res output: O(P × k) — P strings each of length k
*/
func expand(s string) []string {
	candidates := [][]byte{}
	for i := 0; i < len(s); i++ {
		ch := s[i]
		list := []byte{}
		if ch == '{' {
			i++
			for s[i] != '}' {
				if s[i] != ',' {
					list = append(list, s[i])
				}
				i++
			}
		} else {
			list = append(list, ch)
		}
		slices.Sort(list) // sorted options make the DFS below emit words in order
		candidates = append(candidates, list)
	}

	res := []string{}
	word := []byte{}
	var backtracking func(pos int)
	backtracking = func(pos int) {
		if pos == len(candidates) {
			res = append(res, string(word))
			return
		}

		list := candidates[pos]
		for i := 0; i < len(list); i++ {
			word = append(word, list[i])
			backtracking(pos + 1)
			word = word[:len(word)-1]
		}
	}

	backtracking(0)
	return res
}
