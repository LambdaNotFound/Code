"""
LeetCode parentheses problems: longest valid parentheses, minimum remove
to make valid parentheses, minimum add to make parentheses valid, valid
parentheses

translated from go/dsa/stack/parentheses.go
"""

from collections import deque


class Solution:
    """
    32. Longest Valid Parentheses

    Return the length of the longest well-formed substring of s, which
    holds only '(' and ')'.

    Three ways: a stack of indices (here), then DP and two counter passes
    below.

    The stack holds the indices of the '(' not yet matched, above the
    index of the last place no valid run can cross (-1 at the start). A ')'
    pops. If that empties the stack, the ')' had no partner and becomes the
    new boundary; otherwise the run ending here starts just after the top.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/stack/parentheses.go
    """

    def longestValidParentheses(self, s: str) -> int:
        stack: deque[int] = deque()
        stack.append(-1)

        res = 0
        for i, ch in enumerate(s):
            if ch == '(':
                stack.append(i)
            else:
                stack.pop()

                if stack:
                    res = max(res, i - stack[-1])
                else:
                    stack.append(i)

        return res

    # DP: dp[i] is the length of the longest valid run ending at i, 0 unless
    # s[i] == ')'.
    #
    # Case 1: s[i-1] == '('   → direct match "()"
    #         dp[i] = dp[i-2] + 2
    #
    # Case 2: s[i-1] == ')'   → previous char closes its own group "))"
    #     need to check if char BEFORE that group matches
    #     j = i - dp[i-1] - 1
    #     if s[j] == '(' :
    #         dp[i] = dp[i-1] + 2 + dp[j-1]
    #
    # Time: O(n)
    # Space: O(n)
    def longestValidParenthesesDP(self, s: str) -> int:
        n = len(s)
        dp = [0] * n
        res = 0

        for i in range(1, n):
            if s[i] == ')':
                if s[i - 1] == '(':
                    # case 1: direct "()" match
                    dp[i] = dp[i - 2] + 2 if i >= 2 else 2
                elif s[i - 1] == ')':
                    # case 2: ends with "))" — look before inner group
                    j = i - dp[i - 1] - 1
                    if j >= 0 and s[j] == '(':  # j >= 0: s[-1] is the last char
                        dp[i] = dp[i - 1] + 2
                        if j > 0:
                            dp[i] += dp[j - 1]
                res = max(res, dp[i])
        return res

    # Two pointers: count '(' and ')'; a run is valid when the counts are
    # equal. Left to right resets on an unmatched ')', but never sees the
    # counts equal inside "(()", so a second pass right to left, resetting on
    # an unmatched '(', finds it.
    # Time: O(n)
    # Space: O(1)
    def longestValidParenthesesTwoPointers(self, s: str) -> int:
        res = 0

        # pass 1: left → right
        opens, closes = 0, 0
        for ch in s:
            if ch == '(':
                opens += 1
            else:
                closes += 1
            if opens == closes:
                res = max(res, 2 * closes)
            elif closes > opens:
                opens, closes = 0, 0  # unmatched ')' — reset

        # pass 2: right → left
        opens, closes = 0, 0
        for ch in reversed(s):
            if ch == '(':
                opens += 1
            else:
                closes += 1
            if opens == closes:
                res = max(res, 2 * opens)
            elif opens > closes:
                opens, closes = 0, 0  # unmatched '(' — reset

        return res

    """
    1249. Minimum Remove to Make Valid Parentheses

    Remove as few '(' and ')' as possible from s, which also holds
    letters, so that its parentheses are balanced; return any such result.

    Match left to right with a stack of the indices of open '('. A ')'
    with nothing to match is marked for removal at once, and the '(' still
    on the stack at the end are marked too. Every unmatched parenthesis has
    to go, and removing only those leaves the rest balanced. s holds no
    '*', so '*' can mark a removal.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/stack/parentheses.go
    """

    def minRemoveToMakeValid(self, s: str) -> str:
        stack: list[int] = []
        chars = list(s)

        # first pass: track indices of '(' and mark ')' for removal
        for i, ch in enumerate(chars):
            if ch == '(':
                stack.append(i)
            elif ch == ')':
                if stack:
                    stack.pop()
                else:
                    chars[i] = '*'  # mark ')' for removal

        # mark remaining '(' for removal
        for index in stack:
            chars[index] = '*'

        return ''.join(ch for ch in chars if ch != '*')

    """
    921. Minimum Add to Make Parentheses Valid

    Return the fewest '(' or ')' to insert so that s is balanced.

    "()))((" => 4

    A stack would only ever hold '(', so a counter stands in for it. A ')'
    uses up an open '(' if there is one; otherwise it needs a '(' inserted.
    Each '(' still open at the end needs a ')'.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/stack/parentheses.go
    """

    def minAddToMakeValid(self, s: str) -> int:
        unmatched_open = 0  # '(' seen with no matching ')' yet
        unmatched_close = 0  # ')' seen with no matching '(' available

        for ch in s:
            if ch == '(':
                unmatched_open += 1
            elif ch == ')':
                if unmatched_open > 0:
                    unmatched_open -= 1  # matched with a prior '('
                else:
                    unmatched_close += 1  # no '(' available to match
        # each unmatched '(' needs a ')' added, each unmatched ')' needs a '(' added
        return unmatched_open + unmatched_close

    """
    20. Valid Parentheses

    Return whether every bracket in s, of three kinds, is closed by its own
    kind in the right order.

    Push the closer each opener expects. A closer must equal the top, and
    the string is valid when the stack ends empty.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/stack/parentheses.go
    """

    def isValid(self, s: str) -> bool:
        closer = {'(': ')', '[': ']', '{': '}'}
        stack: list[str] = []
        for ch in s:
            if ch in closer:
                stack.append(closer[ch])
            elif not stack or stack.pop() != ch:  # closing bracket
                return False
        return not stack
