package stack

import "strings"

/**
 * 224. Basic Calculator
 *
 * Evaluate s, made of non-negative integers, '+', '-', parentheses and
 * spaces. '-' can also negate ("-1", "-(2 + 3)"); '+' cannot.
 *
 * Input: s = "1 + 1"
 * Output: 2
 * Input: s = " 2-1 + 2 "
 * Output: 3
 * Input: s = "(1+(4+5+2)-3)+(6+8)"
 * Output: 23
 *
 * With only + and -, the value of a group is a running sum. Before each
 * '(', push the sum so far and the sign in front of the '(', then start a
 * fresh sum; at ')', pop them and fold the inner sum in:
 * result = outerResult + outerSign * result. A unary '-' works because
 * the sum starts at 0.
 *
 * Time: O(n)
 * Space: O(n), two entries per open '('
 */
func calculate(s string) int {
	stack := []int{} // stores result + sign before each '('; spaces match no branch
	result, currentNumber, pendingSign := 0, 0, 1
	for _, char := range s {
		if char >= '0' && char <= '9' {
			currentNumber = currentNumber*10 + int(char-'0')
		} else if char == '+' || char == '-' {
			result += pendingSign * currentNumber // commit current number
			currentNumber = 0
			if char == '+' {
				pendingSign = 1
			} else {
				pendingSign = -1
			}
		} else if char == '(' {
			stack = append(stack, result) // save current number
			stack = append(stack, pendingSign)
			result, pendingSign = 0, 1 // start fresh inside parens
		} else if char == ')' {
			result += pendingSign * currentNumber // commit last number in parens
			currentNumber = 0

			outerSign := stack[len(stack)-1] // restore outer context
			stack = stack[:len(stack)-1]
			outerResult := stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			result = outerResult + outerSign*result
		}

	}
	result += pendingSign * currentNumber

	return result
}

// calculateRecursive: recursive descent. A '(' evaluates its group by a
// recursive call, which returns at the matching ')', and the group's value
// is used as the current number. It is calculate3's parser without '*'
// and '/'.
// Time: O(n)
// Space: O(n), a call per open '('
func calculateRecursive(s string) int {
	s = strings.ReplaceAll(s, " ", "")

	pos := 0
	var parse func() int
	parse = func() int {
		stack := []int{}
		currentNumber, pendingSign := 0, 1
		for pos < len(s) {
			char := s[pos]
			pos++

			if char >= '0' && char <= '9' {
				currentNumber = currentNumber*10 + int(char-'0')
			}
			if char == '(' {
				currentNumber = parse()
			}
			if pos == len(s) || char == '+' || char == '-' || char == ')' {
				stack = append(stack, pendingSign*currentNumber)
				if char == ')' {
					break
				}
				currentNumber = 0
				switch char {
				case '+':
					pendingSign = 1
				case '-':
					pendingSign = -1
				}
			}
		}

		total := 0
		for _, val := range stack {
			total += val
		}
		return total
	}

	return parse()
}

/**
 * 227. Basic Calculator II
 *
 * Evaluate s, made of non-negative integers, '+', '-', '*', '/' and
 * spaces, with no parentheses. Division truncates toward zero.
 *
 * Input: s = "3+2*2"
 * Output: 7
 *
 * Keep the operator in front of the current number. When the number
 * ends, apply it: + and - push the number (negated for -), so the stack
 * holds the terms of a sum, while * and / combine the number with the top
 * term at once, which gives them precedence. The answer is the stack's
 * sum.
 *
 * Time: O(n)
 * Space: O(n)
 */
func calculate2(s string) int {
	s = strings.ReplaceAll(s, " ", "")

	stack := []int{}
	currentNumber, pendingSign := 0, '+'
	for i, char := range s {
		if char >= '0' && char <= '9' {
			currentNumber = currentNumber*10 + int(char-'0')
		}
		if i == len(s)-1 || char == '+' || char == '-' || char == '*' || char == '/' {
			switch pendingSign {
			case '+':
				stack = append(stack, currentNumber)
			case '-':
				stack = append(stack, -currentNumber)
			case '*':
				top := stack[len(stack)-1]
				stack[len(stack)-1] = top * currentNumber
			case '/':
				top := stack[len(stack)-1]
				stack[len(stack)-1] = top / currentNumber
			}
			currentNumber = 0
			pendingSign = char
		}
	}

	res := 0
	for _, num := range stack {
		res += num
	}
	return res
}

/**
 * 227. Basic Calculator II variant
 *
 * The same, with the operators spelled as words: add, sub, mul, div.
 *
 * Input: s = "3add2mul2"
 * Output: 7
 *
 * Letters collect in curOp until they spell an operator, which then acts
 * as the operator character does in calculate2.
 *
 * Time: O(n)
 * Space: O(n)
 */
func calculate2Variant(s string) int {
	s = strings.ReplaceAll(s, " ", "")

	stack := []int{}
	num, preOp, curOp := 0, "add", ""
	for i, ch := range s {
		if ch >= '0' && ch <= '9' {
			num = num*10 + int(ch-'0')
		} else {
			curOp += string(ch)
		}

		if i == len(s)-1 || curOp == "add" || curOp == "sub" || curOp == "mul" || curOp == "div" {
			switch {
			case preOp == "add":
				stack = append(stack, num)
			case preOp == "sub":
				stack = append(stack, -num)
			case preOp == "mul":
				stack[len(stack)-1] = stack[len(stack)-1] * num
			case preOp == "div":
				stack[len(stack)-1] = stack[len(stack)-1] / num
			}

			num = 0
			preOp = curOp
			curOp = ""
		}
	}

	res := 0
	for i := range stack {
		res = res + stack[i]
	}
	return res
}

/**
 * 772. Basic Calculator III
 *
 * Evaluate s, made of non-negative integers, '+', '-', '*', '/' and
 * parentheses. Division truncates toward zero.
 *
 * Input:  "1+1"
 * Output: 2
 *
 * Input:  "6-4/2"
 * Output: 4
 *
 * Input:  "2*(5+5*2)/3+(6/2+8)"
 * Output: 21
 *
 * Input:  "(2+6*3+5-(3*14/7+2)*5)+3"
 * Output: -12
 *
 * 227's stack, with recursion for parentheses: a '(' evaluates its group
 * by a recursive call, which returns at the matching ')', and the group's
 * value is used as the current number. This parser is a template for all
 * three calculators: it also solves 227, and 224, where a leading '-'
 * commits a 0 before it.
 *
 * Time: O(n)
 * Space: O(n), a stack and a call per open '('
 */
func calculate3(s string) int {
	s = strings.ReplaceAll(s, " ", "")

	pos := 0

	var parse func() int
	parse = func() int {
		stack := []int{}
		currentNumber, pendingSign := 0, byte('+')

		for pos < len(s) {
			ch := s[pos]
			pos++

			if ch >= '0' && ch <= '9' {
				currentNumber = currentNumber*10 + int(ch-'0')
			}

			if ch == '(' {
				currentNumber = parse() // recurse into parens
			}

			// commit on an operator, a closing paren, or the end of s
			isOperator := ch == '+' || ch == '-' || ch == '*' || ch == '/' || ch == ')'
			if pos == len(s) || isOperator {
				switch pendingSign {
				case '+':
					stack = append(stack, currentNumber)
				case '-':
					stack = append(stack, -currentNumber)
				case '*':
					stack[len(stack)-1] *= currentNumber
				case '/':
					stack[len(stack)-1] /= currentNumber
				}

				if ch == ')' {
					break // commit and return to caller
				}
				currentNumber, pendingSign = 0, ch // only real operators get here
			}

		}

		result := 0
		for _, num := range stack {
			result += num
		}
		return result
	}

	return parse()
}
