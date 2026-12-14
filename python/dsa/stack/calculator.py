"""
LeetCode calculator problems: basic calculator I, II and III, plus a
variant of II with operators spelled as words

translated from go/dsa/stack/calculator.go
"""

from collections import deque


class Solution:
    """
    224. Basic Calculator

    Evaluate s, made of non-negative integers, '+', '-', parentheses and
    spaces. '-' can also negate ("-1", "-(2 + 3)"); '+' cannot.

    Input: s = "1 + 1"
    Output: 2
    Input: s = " 2-1 + 2 "
    Output: 3
    Input: s = "(1+(4+5+2)-3)+(6+8)"
    Output: 23

    With only + and -, the value of a group is a running sum. Before each
    '(', push the sum so far and the sign in front of the '(', then start a
    fresh sum; at ')', pop them and fold the inner sum in:
    result = outerResult + outerSign * result. A unary '-' works because
    the sum starts at 0.

    Time: O(n)
    Space: O(n), two entries per open '('
    translated from go/dsa/stack/calculator.go
    """

    def calculate(self, s: str) -> int:
        s = s.replace(" ", "")
        stack: deque[int] = deque()  # stores result + sign before each '('
        result, current_num, pending_sign = 0, 0, 1  # result -> total accumulator
        for char in s:
            if '0' <= char <= '9':
                current_num = current_num * 10 + int(char)
            elif char == '+' or char == '-':
                result += pending_sign * current_num
                current_num = 0
                pending_sign = 1 if char == '+' else -1
            elif char == '(':
                stack.append(result)
                stack.append(pending_sign)
                result, pending_sign = 0, 1
            elif char == ')':
                result += pending_sign * current_num
                current_num = 0
                outer_sign = stack.pop()
                outer_result = stack.pop()
                result = outer_result + outer_sign * result
        result += pending_sign * current_num

        return result

    # calculateRecursive: recursive descent. A '(' evaluates its group by a
    # recursive call, which returns at the matching ')', and the group's value
    # is used as the current number. It is Go's calculate3 parser without '*'
    # and '/'. Python's default recursion limit stops it near 1000 nested
    # parentheses, and LeetCode's inputs can nest about 150,000 deep, so
    # calculate above is the one to submit.
    # Time: O(n)
    # Space: O(n), a call per open '('
    def calculateRecursive(self, s: str) -> int:
        s = s.replace(" ", "")
        pos = [0]

        def parse() -> int:
            stack: deque[int] = deque()  # stores sign * number for current call stack
            current_num, pending_sign = 0, 1
            while pos[0] < len(s):
                char = s[pos[0]]
                pos[0] += 1
                if '0' <= char <= '9':
                    current_num = current_num * 10 + int(char)
                if char == '(':
                    current_num = parse()
                if pos[0] == len(s) or char == '+' or char == '-' or char == ')':
                    stack.append(pending_sign * current_num)
                    if char == ')':
                        break
                    current_num = 0
                    pending_sign = 1 if char == '+' else -1
            return sum(stack)

        return parse()

    """
    227. Basic Calculator II

    Evaluate s, made of non-negative integers, '+', '-', '*', '/' and
    spaces, with no parentheses. Division truncates toward zero.

    Input: s = "3+2*2"
    Output: 7

    Keep the operator in front of the current number. When the number
    ends, apply it: + and - push the number (negated for -), so the stack
    holds the terms of a sum, while * and / combine the number with the top
    term at once, which gives them precedence. The answer is the stack's
    sum.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/stack/calculator.go
    """

    def calculate2(self, s: str) -> int:
        s = s.replace(' ', '')
        stack: deque[int] = deque()

        current_number, pending_sign = 0, '+'
        for i, char in enumerate(s):
            if '0' <= char <= '9':
                current_number = current_number * 10 + int(char)
            if i == len(s) - 1 or char in '+-*/':
                if pending_sign == '+':
                    stack.append(current_number)
                elif pending_sign == '-':
                    stack.append(-current_number)
                elif pending_sign == '*':
                    stack.append(stack.pop() * current_number)
                elif pending_sign == '/':
                    # int(a / b) truncates like Go's /, exact for 32-bit values
                    stack.append(int(stack.pop() / current_number))
                current_number, pending_sign = 0, char

        return sum(stack)

    """
    227. Basic Calculator II variant

    The same, with the operators spelled as words: add, sub, mul, div.

    Input: s = "3add2mul2"
    Output: 7

    Letters collect in cur_op until they spell an operator, which then
    acts as the operator character does in calculate2.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/stack/calculator.go
    """

    def calculate2Variant(self, s: str) -> int:
        s = s.replace(" ", "")
        stack: list[int] = []
        num, pre_op, cur_op = 0, "add", ""
        for i, ch in enumerate(s):
            if '0' <= ch <= '9':
                num = num * 10 + int(ch)
            else:
                cur_op += ch

            if i == len(s) - 1 or cur_op in ("add", "sub", "mul", "div"):
                if pre_op == "add":
                    stack.append(num)
                elif pre_op == "sub":
                    stack.append(-num)
                elif pre_op == "mul":
                    stack[-1] *= num
                elif pre_op == "div":
                    stack[-1] = int(stack[-1] / num)
                num, pre_op, cur_op = 0, cur_op, ""

        return sum(stack)

    """
    772. Basic Calculator III

    Evaluate s, made of non-negative integers, '+', '-', '*', '/' and
    parentheses. Division truncates toward zero.

    Input:  "1+1"
    Output: 2

    Input:  "6-4/2"
    Output: 4

    Input:  "2*(5+5*2)/3+(6/2+8)"
    Output: 21

    Input:  "(2+6*3+5-(3*14/7+2)*5)+3"
    Output: -12

    227's stack, with a frame per open parenthesis. Go recurses at each
    '('; Python's recursion limit (1000) is below the 5000 levels that
    LeetCode's 10^4 characters allow, so here a '(' parks the outer stack
    and the operator in front of the '(' on frames and starts a fresh
    stack. A ')' sums the group, makes that sum the current number, and
    restores the outer stack and operator. This also solves 227, and 224,
    where a leading '-' commits a 0 before it.

    Time: O(n)
    Space: O(n), one frame per open '('
    translated from go/dsa/stack/calculator.go
    """

    def calculate3(self, s: str) -> int:
        def apply(stack: list[int], op: str, num: int) -> None:
            if op == '+':
                stack.append(num)
            elif op == '-':
                stack.append(-num)
            elif op == '*':
                stack[-1] *= num
            else:
                stack[-1] = int(stack[-1] / num)  # truncates, like Go's /

        frames: list[tuple[list[int], str]] = []  # (outer stack, op before '(')
        stack: list[int] = []
        num, op = 0, '+'
        for ch in s.replace(" ", ""):
            if '0' <= ch <= '9':
                num = num * 10 + int(ch)
            elif ch == '(':
                frames.append((stack, op))
                stack, op = [], '+'
            elif ch == ')':
                apply(stack, op, num)
                num = sum(stack)  # the group's value is the next number
                stack, op = frames.pop()
            else:  # an operator commits the number in front of it
                apply(stack, op, num)
                num, op = 0, ch
        apply(stack, op, num)
        return sum(stack)
