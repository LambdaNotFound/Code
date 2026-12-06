"""
LeetCode design problems: max stack

translated from go/dsa/design/max_stack.go
"""

import heapq

"""
716. Max Stack

Design a max stack that supports push, pop, top, peekMax and popMax. If
there is more than one maximum element, popMax removes only the top-most one.

Doubly linked list in push order, plus a dict from each value to its list
nodes in push order, so the last one is the top-most copy.

Time: push, pop, top O(1); peekMax, popMax O(d) for d distinct values,
because Python has no tree map to keep the keys sorted
Space: O(n)
translated from go/dsa/design/max_stack.go
"""


class _Node:
    __slots__ = ("val", "prev", "next")

    def __init__(self, val: int = 0) -> None:
        self.val = val
        self.prev: _Node | None = None
        self.next: _Node | None = None


class MaxStack:
    def __init__(self):
        self.head, self.tail = _Node(), _Node()  # dummies; the stack's top is tail.prev
        self.head.next, self.tail.prev = self.tail, self.head
        self.nodes: dict[int, list[_Node]] = {}  # value → its nodes in push order

    def push(self, x: int) -> None:
        node = _Node(x)
        node.prev, node.next = self.tail.prev, self.tail
        self.tail.prev.next = node
        self.tail.prev = node
        self.nodes.setdefault(x, []).append(node)

    def pop(self) -> int:
        node = self.tail.prev
        self._remove(node)
        return node.val

    def top(self) -> int:
        return self.tail.prev.val

    def peekMax(self) -> int:
        return max(self.nodes)

    def popMax(self) -> int:
        node = self.nodes[max(self.nodes)][-1]  # the most recently pushed copy
        self._remove(node)
        return node.val

    def _remove(self, node: _Node) -> None:
        """Unlinks node, which is the last entry of its value's list."""
        node.prev.next, node.next.prev = node.next, node.prev
        copies = self.nodes[node.val]
        copies.pop()
        if not copies:
            del self.nodes[node.val]


# MaxStackHeap: a stack and a max-heap over the same entries, with lazy
# deletion. Each push gets an id, and the heap breaks ties by the larger id,
# so popMax takes the top-most copy. pop removes an entry from the stack only
# and popMax from the heap only, marking its id removed; the other structure
# drops it when it next reaches its top. heapq is a min-heap, so the heap
# holds (-val, -id). This is LeetCode's follow-up.
# Time: push O(log n); pop, top O(1) amortized; peekMax, popMax O(log n) amortized
# Space: O(n)
class MaxStackHeap:
    def __init__(self):
        self.stack: list[tuple[int, int]] = []  # (val, id)
        self.heap: list[tuple[int, int]] = []  # (-val, -id)
        self.removed: set[int] = set()  # ids gone from one structure, still in the other
        self.next_id = 0

    def push(self, x: int) -> None:
        self.stack.append((x, self.next_id))
        heapq.heappush(self.heap, (-x, -self.next_id))
        self.next_id += 1

    def pop(self) -> int:
        self._trim_stack()
        val, entry_id = self.stack.pop()
        self.removed.add(entry_id)  # still in the heap
        return val

    def top(self) -> int:
        self._trim_stack()
        return self.stack[-1][0]

    def peekMax(self) -> int:
        self._trim_heap()
        return -self.heap[0][0]

    def popMax(self) -> int:
        self._trim_heap()
        neg_val, neg_id = heapq.heappop(self.heap)
        self.removed.add(-neg_id)  # still in the stack
        return -neg_val

    def _trim_stack(self) -> None:
        # each id leaves both structures once, so its mark can go too
        while self.stack and self.stack[-1][1] in self.removed:
            self.removed.remove(self.stack.pop()[1])

    def _trim_heap(self) -> None:
        while self.heap and -self.heap[0][1] in self.removed:
            self.removed.remove(-heapq.heappop(self.heap)[1])
