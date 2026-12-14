package stack

import (
	"strconv"
	"strings"
)

/**
 * 150. Evaluate Reverse Polish Notation
 *
 * Evaluate an arithmetic expression in postfix order, where each operator
 * follows its two operands. Division truncates toward zero.
 *
 * Push each number. An operator pops its right operand, then its left,
 * and pushes the result, so the stack holds the values of the
 * subexpressions still waiting for an operator.
 *
 * Time: O(n)
 * Space: O(n)
 */
func evalRPN(tokens []string) int {
	stack := make([]int, 0)

	for _, token := range tokens {
		val, err := strconv.Atoi(token)
		if err == nil {
			stack = append(stack, val)
			continue
		}

		// pop two operands — right before left
		right := stack[len(stack)-1]
		stack = stack[:len(stack)-1]

		left := stack[len(stack)-1]
		stack = stack[:len(stack)-1]

		switch token {
		case "+":
			stack = append(stack, left+right)
		case "-":
			stack = append(stack, left-right)
		case "*":
			stack = append(stack, left*right)
		case "/":
			stack = append(stack, left/right)
		}
	}

	return stack[0]
}

/**
 * 844. Backspace String Compare
 *
 * Return whether s and t are equal once typed into an editor where '#'
 * is a backspace (a backspace on empty text does nothing).
 *
 * Type each string onto a stack: a letter is pushed, a '#' pops if it
 * can. Compare what is left.
 *
 * Time: O(n + m)
 * Space: O(n + m)
 */
func backspaceCompare(s string, t string) bool {
	process := func(str string) string {
		stack := make([]byte, 0)
		for i := range str {
			if str[i] == '#' {
				if len(stack) > 0 {
					stack = stack[:len(stack)-1]
				}
			} else {
				stack = append(stack, str[i])
			}
		}
		return string(stack)
	}

	return process(s) == process(t)
}

// Follow-up, O(1) space: walk both strings from the end. Each '#' adds one
// to a skip count and each letter spends one, so the next letter that
// survives is found without building the text. Compare the survivors in
// pairs; the strings are equal when both run out together.
// Time: O(n + m)
// Space: O(1)
func backspaceCompareTwoPointers(s string, t string) bool {
	// nextKept returns the index of the last letter at or before k that no
	// '#' deletes, or -1
	nextKept := func(str string, k int) int {
		skip := 0
		for ; k >= 0; k-- {
			if str[k] == '#' {
				skip++
			} else if skip > 0 {
				skip--
			} else {
				break
			}
		}
		return k
	}

	i, j := len(s)-1, len(t)-1
	for {
		i, j = nextKept(s, i), nextKept(t, j)
		if i < 0 || j < 0 {
			return i < 0 && j < 0
		}
		if s[i] != t[j] {
			return false
		}
		i--
		j--
	}
}

/**
 * 735. Asteroid Collision
 *
 * Asteroids move along a line, positive ones right and negative ones
 * left, all at the same speed. When two meet, the smaller explodes, and
 * equal sizes both explode. Return the asteroids left after every
 * collision.
 *
 * Only a right-mover followed by a left-mover can meet. Keep the
 * survivors so far on a stack. A new left-mover fights the right-movers
 * on top until it dies or none is left; anything else is pushed.
 *
 * Time: O(n), each asteroid is pushed and popped at most once
 * Space: O(n)
 */
func asteroidCollision(asteroids []int) []int {
	st := []int{}
	for _, asteroid := range asteroids {
		alive := true
		for alive && asteroid < 0 && len(st) > 0 && st[len(st)-1] > 0 {
			top := st[len(st)-1]
			if top < -asteroid { // asteroid wins, pop and keep fighting
				st = st[:len(st)-1]
			} else if top == -asteroid { // mutual destruction
				st = st[:len(st)-1]
				alive = false
			} else { // top wins, asteroid dies
				alive = false
			}
		}
		if alive {
			st = append(st, asteroid)
		}
	}
	return st
}

/**
 * 1209. Remove All Adjacent Duplicates in String II
 *
 * Repeatedly remove k adjacent equal letters from s until no such run is
 * left, and return the result.
 *
 * Keep a stack of (letter, run length). A letter equal to the top's
 * lengthens that run; any other letter starts a new one. A run that
 * reaches k is popped, which lets the runs on either side of it meet, as
 * removing it from s would.
 *
 * Time: O(n)
 * Space: O(n)
 */
func removeDuplicates(s string, k int) string {
	type pair struct {
		val  byte
		freq int
	}

	stk := []pair{}
	for i := 0; i < len(s); i++ {
		c := s[i]
		if len(stk) > 0 && stk[len(stk)-1].val == c {
			stk[len(stk)-1].freq++
		} else {
			stk = append(stk, pair{c, 1})
		}

		// pop immediately when freq reaches k
		if stk[len(stk)-1].freq == k {
			stk = stk[:len(stk)-1]
		}
	}

	var sb strings.Builder
	for _, p := range stk {
		sb.WriteString(strings.Repeat(string(p.val), p.freq))
	}
	return sb.String()
}

// removeDuplicatesRescan pushes each letter, then checks whether the last
// k letters on the stack are equal and drops them if so.
// Time: O(n·k): on "a"×(k-1) + "b" repeated, each new 'a' rescans the
// earlier a's in its window (0.2 s at n = 10^5, k = 10^4, against under
// 1 ms for removeDuplicates)
// Space: O(n)
func removeDuplicatesRescan(s string, k int) string {
	stack := []rune{}
	for _, r := range s {
		stack = append(stack, r) // must push first, ("aaaa", 2) => ""
		if len(stack) >= k {
			i := len(stack) - k
			// check if last k runes from the stack are the same
			for i < len(stack) && stack[i] == stack[len(stack)-1] {
				i++
			}
			if i == len(stack) {
				stack = stack[:len(stack)-k]
			}
		}
	}
	return string(stack)
}

/**
 * 394. Decode String
 *
 * Expand an encoding where k[text] stands for text repeated k times;
 * groups can nest.
 *
 * Input: s = "3[a]2[bc]"
 * Output: "aaabcbc"
 *
 * Input: s = "3[a2[c]]"
 * Output: "accaccacc"
 *
 * Input: s = "2[abc]3[cd]ef"
 * Output: "abcabccdcdcdef"
 *
 * Push every character but ']' as a one-letter string. A ']' pops back
 * to its '[' to collect the group's text, pops the digits before that
 * for k, and pushes the text repeated k times as one piece, so the group
 * around it treats it like a letter.
 *
 * Time: O(|s|·L), L the output length: over the whole run at most 2|s|
 * pieces are popped, and each costs a copy of at most L characters
 * Space: O(L)
 */
func decodeString(s string) string {
	// stack stores either string segments or digits
	stack := make([]string, 0)

	for _, c := range s {
		if c != ']' {
			stack = append(stack, string(c))
		} else {
			// pop until '[' to get the substring
			substr := ""
			for stack[len(stack)-1] != "[" {
				substr = stack[len(stack)-1] + substr
				stack = stack[:len(stack)-1]
			}
			stack = stack[:len(stack)-1] // pop '['

			// pop digits to get the repeat count
			k := ""
			for len(stack) > 0 && stack[len(stack)-1] >= "0" && stack[len(stack)-1] <= "9" {
				k = stack[len(stack)-1] + k
				stack = stack[:len(stack)-1]
			}
			num, _ := strconv.Atoi(k)

			// push expanded string back onto stack
			stack = append(stack, strings.Repeat(substr, num))
		}
	}

	return strings.Join(stack, "")
}
