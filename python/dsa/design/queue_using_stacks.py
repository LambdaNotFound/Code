"""
LeetCode design problems: queue using stacks

translated from go/dsa/design/queue_using_stacks.go
"""

"""
232. Implement Queue using Stacks

Push onto inbox. Pop and peek read outbox, refilling it from inbox only when
it is empty; the refill reverses inbox, so the oldest element ends on top.

Time: push, empty O(1); pop, peek O(1) amortized, since each element moves once
Space: O(n)
translated from go/dsa/design/queue_using_stacks.go
"""


class MyQueue:
    def __init__(self):
        self.inbox: list[int] = []  # push stack
        self.outbox: list[int] = []  # pop stack

    def push(self, x: int) -> None:
        self.inbox.append(x)

    def pop(self) -> int:
        self._transfer()
        return self.outbox.pop()

    def peek(self) -> int:
        self._transfer()
        return self.outbox[-1]

    def empty(self) -> bool:
        return not self.inbox and not self.outbox

    def _transfer(self) -> None:
        # only when outbox is empty — preserving FIFO order
        if not self.outbox:
            while self.inbox:
                self.outbox.append(self.inbox.pop())
