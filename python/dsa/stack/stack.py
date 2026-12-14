"""
LeetCode stack problems: evaluate reverse Polish notation, backspace
string compare, asteroid collision, remove all adjacent duplicates in
string II, decode string

translated from go/dsa/stack/stack.go
"""

from collections import deque


class Solution:
    """
    150. Evaluate Reverse Polish Notation

    Evaluate an arithmetic expression in postfix order, where each operator
    follows its two operands. Division truncates toward zero.

    Push each number. An operator pops its right operand, then its left,
    and pushes the result, so the stack holds the values of the
    subexpressions still waiting for an operator.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/stack/stack.go
    """

    def evalRPN(self, tokens: list[str]) -> int:
        stack: list[int] = []
        for token in tokens:
            if token not in ("+", "-", "*", "/"):
                stack.append(int(token))
                continue

            right = stack.pop()  # pop two operands — right before left
            left = stack.pop()
            if token == "+":
                stack.append(left + right)
            elif token == "-":
                stack.append(left - right)
            elif token == "*":
                stack.append(left * right)
            else:
                # // floors; int(a / b) truncates like Go's /, and is exact
                # for 32-bit values
                stack.append(int(left / right))
        return stack[0]

    """
    844. Backspace String Compare

    Return whether s and t are equal once typed into an editor where '#'
    is a backspace (a backspace on empty text does nothing).

    Type each string onto a stack: a letter is pushed, a '#' pops if it
    can. Compare what is left.

    Time: O(n + m)
    Space: O(n + m)
    translated from go/dsa/stack/stack.go
    """

    def backspaceCompare(self, s: str, t: str) -> bool:
        def process(text: str) -> list[str]:
            stack: list[str] = []
            for ch in text:
                if ch == "#":
                    if stack:
                        stack.pop()
                else:
                    stack.append(ch)
            return stack

        return process(s) == process(t)

    # Follow-up, O(1) space: walk both strings from the end. Each '#' adds one
    # to a skip count and each letter spends one, so the next letter that
    # survives is found without building the text. Compare the survivors in
    # pairs; the strings are equal when both run out together.
    # Time: O(n + m)
    # Space: O(1)
    def backspaceCompareTwoPointers(self, s: str, t: str) -> bool:
        def next_kept(text: str, k: int) -> int:
            """The index of the last letter at or before k that no '#'
            deletes, or -1."""
            skip = 0
            while k >= 0:
                if text[k] == "#":
                    skip += 1
                elif skip > 0:
                    skip -= 1
                else:
                    break
                k -= 1
            return k

        i, j = len(s) - 1, len(t) - 1
        while True:
            i, j = next_kept(s, i), next_kept(t, j)
            if i < 0 or j < 0:
                return i < 0 and j < 0
            if s[i] != t[j]:
                return False
            i, j = i - 1, j - 1

    """
    735. Asteroid Collision

    Asteroids move along a line, positive ones right and negative ones
    left, all at the same speed. When two meet, the smaller explodes, and
    equal sizes both explode. Return the asteroids left after every
    collision.

    Only a right-mover followed by a left-mover can meet. Keep the
    survivors so far on a stack. A new left-mover fights the right-movers
    on top until it dies or none is left; anything else is pushed.

    Time: O(n), each asteroid is pushed and popped at most once
    Space: O(n)
    translated from go/dsa/stack/stack.go
    """

    def asteroidCollision(self, asteroids: list[int]) -> list[int]:
        st: list[int] = []
        for asteroid in asteroids:
            alive = True
            while alive and asteroid < 0 and st and st[-1] > 0:
                top = st[-1]
                if top < -asteroid:  # asteroid wins, pop and keep fighting
                    st.pop()
                elif top == -asteroid:  # mutual destruction
                    st.pop()
                    alive = False
                else:  # top wins, asteroid dies
                    alive = False
            if alive:
                st.append(asteroid)
        return st

    """
    1209. Remove All Adjacent Duplicates in String II

    Repeatedly remove k adjacent equal letters from s until no such run is
    left, and return the result.

    Keep a stack of (letter, run length). A letter equal to the top's
    lengthens that run; any other letter starts a new one. A run that
    reaches k is popped, which lets the runs on either side of it meet, as
    removing it from s would.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/stack/stack.go
    """

    def removeDuplicates(self, s: str, k: int) -> str:
        stack: deque[tuple[str, int]] = deque()
        for ch in s:
            if stack and stack[-1][0] == ch:  # checks if stack is empty
                char, count = stack.pop()
                stack.append((char, count + 1))
            else:
                stack.append((ch, 1))

            if stack[-1][1] == k:  # Time complexity: O(n)
                stack.pop()

        return ''.join(ch * count for ch, count in stack)

    # removeDuplicatesRescan pushes each letter, then checks whether the last
    # k letters on the stack are equal and drops them if so.
    # Time: O(n·k): on "a"×(k-1) + "b" repeated, each new 'a' rescans the
    # earlier a's in its window
    # Space: O(n)
    def removeDuplicatesRescan(self, s: str, k: int) -> str:
        stack: deque = deque()
        for _, ch in enumerate(s):
            stack.append(ch)  # must push first, ("aaaa", 2) => ""

            if len(stack) >= k:
                i = len(stack) - k

                while i < len(stack) and stack[i] == stack[-1]:  # Time: O(n·k) overall
                    i += 1

                if i == len(stack):
                    for _ in range(k):
                        stack.pop()

        return ''.join(stack)

    """
    394. Decode String

    Expand an encoding where k[text] stands for text repeated k times;
    groups can nest.

    Input: s = "3[a]2[bc]"
    Output: "aaabcbc"

    Input: s = "3[a2[c]]"
    Output: "accaccacc"

    Input: s = "2[abc]3[cd]ef"
    Output: "abcabccdcdcdef"

    Push every character but ']' as a one-letter string. A ']' pops back
    to its '[' to collect the group's text, pops the digits before that
    for k, and pushes the text repeated k times as one piece, so the group
    around it treats it like a letter.

    Time: O(|s|·L), L the output length: over the whole run at most 2|s|
    pieces are popped, and each costs a copy of at most L characters
    Space: O(L)
    translated from go/dsa/stack/stack.go
    """

    def decodeString(self, s: str) -> str:
        stack: deque[str] = deque()
        for char in s:
            if char != ']':
                stack.append(char)
            else:
                letters, nums = '', ''
                while stack[-1] != '[':
                    letters = stack.pop() + letters
                stack.pop()
                while stack and '0' <= stack[-1] <= '9':
                    nums = stack.pop() + nums
                stack.append(letters * int(nums))
        return ''.join(stack)
