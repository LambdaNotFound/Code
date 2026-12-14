package stack

/**
 * 32. Longest Valid Parentheses
 *
 * Return the length of the longest well-formed substring of s, which
 * holds only '(' and ')'.
 *
 * Three ways: a stack of indices (here), then DP and two counter passes
 * below.
 *
 * The stack holds the indices of the '(' not yet matched, above the
 * index of the last place no valid run can cross (-1 at the start). A ')'
 * pops. If that empties the stack, the ')' had no partner and becomes the
 * new boundary; otherwise the run ending here starts just after the top.
 *
 * Time: O(n)
 * Space: O(n)
 */
func longestValidParentheses(s string) int {
	stack := []int{-1} // boundary: track the invalid indices
	res := 0

	for i := 0; i < len(s); i++ {
		if s[i] == '(' {
			stack = append(stack, i) // push index of '('
		} else {
			stack = stack[:len(stack)-1] // pop the matching '(' or the boundary

			if len(stack) == 0 {
				stack = append(stack, i) // new boundary: unmatched ')'
			} else {
				res = max(res, i-stack[len(stack)-1]) // valid length
			}
		}
	}
	return res
}

// DP: dp[i] is the length of the longest valid run ending at i, 0 unless
// s[i] == ')'.
//
// Case 1: s[i-1] == '('   → direct match "()"
//
//	dp[i] = dp[i-2] + 2
//
// Case 2: s[i-1] == ')'   → previous char closes its own group "))"
//
//	need to check if char BEFORE that group matches
//	j = i - dp[i-1] - 1
//	if s[j] == '(' :
//	    dp[i] = dp[i-1] + 2 + dp[j-1]
//
// Time: O(n)
// Space: O(n)
func longestValidParenthesesDP(s string) int {
	n := len(s)
	dp := make([]int, n)
	res := 0

	for i := 1; i < n; i++ {
		if s[i] == ')' {
			if s[i-1] == '(' {
				// case 1: direct "()" match
				if i >= 2 {
					dp[i] = dp[i-2] + 2
				} else {
					dp[i] = 2
				}
			} else if s[i-1] == ')' {
				// case 2: ends with "))" — look before inner group
				j := i - dp[i-1] - 1
				if j >= 0 && s[j] == '(' {
					dp[i] = dp[i-1] + 2
					if j > 0 {
						dp[i] += dp[j-1]
					}
				}
			}
			res = max(res, dp[i])
		}
	}
	return res
}

// Two pointers: count '(' and ')'; a run is valid when the counts are
// equal. Left to right resets on an unmatched ')', but never sees the
// counts equal inside "(()", so a second pass right to left, resetting on
// an unmatched '(', finds it.
// Time: O(n)
// Space: O(1)
func longestValidParenthesesTwoPointers(s string) int {
	res := 0

	// pass 1: left → right
	opens, closes := 0, 0
	for i := 0; i < len(s); i++ {
		if s[i] == '(' {
			opens++
		} else {
			closes++
		}
		if opens == closes {
			res = max(res, 2*closes)
		} else if closes > opens {
			opens, closes = 0, 0 // unmatched ')' — reset
		}
	}

	// pass 2: right → left
	opens, closes = 0, 0
	for i := len(s) - 1; i >= 0; i-- {
		if s[i] == '(' {
			opens++
		} else {
			closes++
		}
		if opens == closes {
			res = max(res, 2*opens)
		} else if opens > closes {
			opens, closes = 0, 0 // unmatched '(' — reset
		}
	}

	return res
}

/**
 * 1249. Minimum Remove to Make Valid Parentheses
 *
 * Remove as few '(' and ')' as possible from s, which also holds
 * letters, so that its parentheses are balanced; return any such result.
 *
 * Match left to right with a stack of the indices of open '('. A ')'
 * with nothing to match is marked for removal at once, and the '(' still
 * on the stack at the end are marked too. Every unmatched parenthesis has
 * to go, and removing only those leaves the rest balanced. s holds no
 * '*', so '*' can mark a removal.
 *
 * Time: O(n)
 * Space: O(n)
 */
func minRemoveToMakeValid(s string) string {
	var stack []int
	chars := []rune(s)

	// first pass: track indices of '(' and mark ')' for removal
	for i, char := range chars {
		if char == '(' {
			stack = append(stack, i)
		} else if char == ')' {
			if len(stack) > 0 {
				stack = stack[:len(stack)-1]
			} else {
				chars[i] = '*' // mark ')' for removal
			}
		}
	}

	// mark remaining '(' for removal
	for _, index := range stack {
		chars[index] = '*' // mark '(' for removal
	}

	result := make([]rune, 0, len(chars))
	for _, char := range chars {
		if char != '*' {
			result = append(result, char)
		}
	}

	return string(result)
}

/**
 * 921. Minimum Add to Make Parentheses Valid
 *
 * Return the fewest '(' or ')' to insert so that s is balanced.
 *
 * "()))((" => 4
 *
 * A stack would only ever hold '(', so a counter stands in for it. A ')'
 * uses up an open '(' if there is one; otherwise it needs a '(' inserted.
 * Each '(' still open at the end needs a ')'.
 *
 * Time: O(n)
 * Space: O(1)
 */
func minAddToMakeValid(s string) int {
	unmatchedOpen := 0  // '(' seen with no matching ')' yet
	unmatchedClose := 0 // ')' seen with no matching '(' available

	for _, ch := range s {
		if ch == '(' {
			unmatchedOpen++
		} else if ch == ')' {
			if unmatchedOpen > 0 {
				unmatchedOpen-- // matched with a prior '('
			} else {
				unmatchedClose++ // no '(' available to match
			}
		}
	}
	// each unmatched '(' needs a ')' added, each unmatched ')' needs a '(' added
	return unmatchedOpen + unmatchedClose
}

/**
 * 20. Valid Parentheses
 *
 * Return whether every bracket in s, of three kinds, is closed by its own
 * kind in the right order.
 *
 * Push the closer each opener expects. A closer must equal the top, and
 * the string is valid when the stack ends empty.
 *
 * Time: O(n)
 * Space: O(n)
 */
func isValid(s string) bool {
	stack := make([]byte, 0, len(s))
	for i := range s {
		switch s[i] {
		case '(':
			stack = append(stack, ')')
		case '[':
			stack = append(stack, ']')
		case '{':
			stack = append(stack, '}')
		default: // closing bracket
			if len(stack) == 0 || stack[len(stack)-1] != s[i] {
				return false
			}
			stack = stack[:len(stack)-1]
		}
	}
	return len(stack) == 0
}
