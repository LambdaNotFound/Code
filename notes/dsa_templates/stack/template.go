// Package stack holds last-in-first-out processing: matching nested
// pairs, evaluating expressions, and saving an outer context while an inner
// one is built. Monotonic stacks are in ../mono_stack. A slice is the stack:
// append pushes, s[len(s)-1] peeks, s[:len(s)-1] pops. Lines marked SLOT
// change from problem to problem.
package stack

import (
	"bytes"
	"strconv"
)

// IsValid reports whether every bracket closes the most recent open one.
// 20; 1249 and 32 push indices instead, to find the unmatched ones; 921 only
// needs a counter.
func IsValid(s string) bool {
	opener := map[byte]byte{')': '(', ']': '[', '}': '{'} // SLOT: the pairs
	stack := make([]byte, 0, len(s))
	for i := range len(s) {
		open, isClose := opener[s[i]]
		if !isClose {
			stack = append(stack, s[i])
			continue
		}
		if len(stack) == 0 || stack[len(stack)-1] != open {
			return false
		}
		stack = stack[:len(stack)-1]
	}
	return len(stack) == 0
}

// EvalRPN evaluates reverse Polish notation: operands push, an operator pops
// two and pushes the result. Pop order matters: the first pop is the right
// operand. Go's / truncates toward zero, as the problem asks. 150.
func EvalRPN(tokens []string) int {
	stack := make([]int, 0, len(tokens))
	for _, t := range tokens {
		n := len(stack)
		switch t {
		case "+":
			stack[n-2] += stack[n-1]
		case "-":
			stack[n-2] -= stack[n-1]
		case "*":
			stack[n-2] *= stack[n-1]
		case "/":
			stack[n-2] /= stack[n-1]
		default:
			v, _ := strconv.Atoi(t) // the input is valid
			stack = append(stack, v)
			continue
		}
		stack = stack[:n-1]
	}
	return stack[0]
}

// Calculate evaluates an expression with + - * /, parentheses, spaces and
// unary minus. Each level keeps a stack of terms: + and - push a new term,
// * and / fold into the last one, so precedence needs no second stack. A
// '(' recurses and its value becomes the next operand; ')' ends the level.
// 224, 227, 772, 770.
func Calculate(s string) int {
	i := 0
	var eval func() int
	eval = func() int {
		var terms []int
		num, op := 0, byte('+') // op is the operator before num
		for i < len(s) {
			c := s[i]
			i++
			switch {
			case c >= '0' && c <= '9':
				num = num*10 + int(c-'0')
			case c == '(':
				num = eval()
			}
			if c == '+' || c == '-' || c == '*' || c == '/' || c == ')' || i == len(s) {
				switch op { // SLOT: operators and precedence
				case '+':
					terms = append(terms, num)
				case '-':
					terms = append(terms, -num)
				case '*':
					terms[len(terms)-1] *= num
				case '/':
					terms[len(terms)-1] /= num
				}
				if c == ')' {
					break
				}
				num, op = 0, c
			}
		}
		sum := 0
		for _, t := range terms {
			sum += t
		}
		return sum
	}
	return eval()
}

// DecodeString expands k[encoded] groups, nested to any depth. '[' pushes
// the text so far and the pending count; ']' pops them and appends the
// inner text repeated. 394, 726, 1106.
func DecodeString(s string) string {
	type frame struct {
		prefix []byte
		k      int
	}
	var stack []frame
	var cur []byte
	k := 0
	for i := range len(s) {
		switch c := s[i]; {
		case c >= '0' && c <= '9':
			k = k*10 + int(c-'0')
		case c == '[':
			stack = append(stack, frame{cur, k})
			cur, k = nil, 0
		case c == ']':
			top := stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			cur = append(top.prefix, bytes.Repeat(cur, top.k)...) // SLOT: how a group closes
		default:
			cur = append(cur, c)
		}
	}
	return string(cur)
}
