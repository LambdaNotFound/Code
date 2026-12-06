"""
LeetCode design problems: min stack

translated from go/dsa/design/min_stack.go
"""

"""
155. Min Stack

MinStack() initializes the stack object.
    void push(int val) pushes the element val onto the stack.
    void pop() removes the element on the top of the stack.
    int top() gets the top element of the stack.
    int getMin() retrieves the minimum element in the stack.

You must implement a solution with O(1) time complexity for each function.

A second stack holds the minimums: push a value there when it is <= the
current minimum, and pop it when it leaves the main stack. The <= keeps one
copy per duplicate of the minimum, so popping one copy leaves the others.

Time: O(1) for each operation
Space: O(n)
translated from go/dsa/design/min_stack.go
"""


class MinStack:
    def __init__(self):
        self.data: list[int] = []  # elements stack
        self.mins: list[int] = []  # minimums stack

    def push(self, val: int) -> None:
        self.data.append(val)
        if not self.mins or val <= self.mins[-1]:
            self.mins.append(val)

    def pop(self) -> None:
        if self.data.pop() == self.mins[-1]:
            self.mins.pop()

    def top(self) -> int:
        return self.data[-1]

    def getMin(self) -> int:
        return self.mins[-1]
