"""
LeetCode design problems: maximum frequency stack

translated from go/dsa/design/maximum_frequency_stack.go
"""

from collections import defaultdict

"""
895. Maximum Frequency Stack

Design a stack-like data structure to push elements to the stack and pop the most frequent element from the stack. Implement the FreqStack class:

FreqStack() constructs an empty frequency stack.
void push(int val) pushes an integer val onto the top of the stack.
int pop() removes and returns the most frequent element in the stack. If there is a tie for the most frequent element, the element closest to the stack's top is removed and returned.

One stack per frequency: a value pushed for the k-th time goes on stack k,
so pop takes the top of the highest non-empty stack. A value keeps its
copies on the lower stacks, which pop reaches once max_freq drops.

Time: O(1) average for push and pop
Space: O(n)
translated from go/dsa/design/maximum_frequency_stack.go
"""


class FreqStack:
    def __init__(self):
        self.freq: dict[int, int] = defaultdict(int)  # val → its current frequency
        self.group: dict[int, list[int]] = defaultdict(list)  # frequency → stack of vals
        self.max_freq = 0

    def push(self, val: int) -> None:
        self.freq[val] += 1
        cur_freq = self.freq[val]
        self.group[cur_freq].append(val)
        self.max_freq = max(self.max_freq, cur_freq)

    def pop(self) -> int:
        stack = self.group[self.max_freq]
        top = stack.pop()
        if not stack:
            self.max_freq -= 1
        self.freq[top] -= 1
        return top
