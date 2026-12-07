"""
LeetCode DFS problems: nested lists

translated from go/dsa/dfs/nested_integer.go
"""

from collections import deque


class NestedInteger:
    """LeetCode's interface for 339 and 341, implemented here for the tests."""

    def __init__(self, value: "int | list[NestedInteger]") -> None:
        self._value = value

    def isInteger(self) -> bool:
        return isinstance(self._value, int)

    def getInteger(self) -> int:
        return self._value

    def getList(self) -> "list[NestedInteger]":
        return self._value


class Solution:
    """
    339. Nested List Weight Sum

    Each integer counts its value times its depth, the number of lists around it.

    Example 1:
    Input:  [[1,1],2,[1,1]]
    Output: 10
    Explanation: Four 1's at depth 2, one 2 at depth 1.
                 1*2 + 1*2 + 2*1 + 1*2 + 1*2 = 10

    BFS by level: the depth goes up by one with each level of the queue.
    Time: O(n) for n integers and lists in all
    Space: O(n) for the queue
    translated from go/dsa/dfs/nested_integer.go
    """

    def depthSum(self, nestedList: list[NestedInteger]) -> int:
        queue = deque(nestedList)
        total, depth = 0, 1
        while queue:
            for _ in range(len(queue)):  # one level
                item = queue.popleft()
                if item.isInteger():
                    total += item.getInteger() * depth
                else:
                    queue.extend(item.getList())
            depth += 1
        return total

    # depthSumDFS: the same sum by recursion, passing the depth down. LeetCode
    # caps the depth at 50, well inside Python's recursion limit.
    # Time: O(n)
    # Space: O(d) for the recursion, d the deepest nesting
    def depthSumDFS(self, nestedList: list[NestedInteger]) -> int:
        def dfs(items: list[NestedInteger], depth: int) -> int:
            return sum(
                item.getInteger() * depth if item.isInteger() else dfs(item.getList(), depth + 1)
                for item in items
            )

        return dfs(nestedList, 1)


"""
341. Flatten Nested List Iterator

You are given a nested list of integers nestedList. Each element is either
an integer or a list whose elements may also be integers or other lists.
Implement an iterator to flatten it.

Example 1:

Input:  nestedList = [[1,1],2,[1,1]]
Output: [1,1,2,1,1]
Example 2:

Input:  nestedList = [1,[4,[6]]]
Output: [1,4,6]

Flatten the whole list in the constructor; next and hasNext only walk the list.
Time: constructor O(n), next and hasNext O(1)
Space: O(n) for the flattened values
translated from go/dsa/dfs/nested_integer.go
"""


class NestedIterator:
    def __init__(self, nestedList: list[NestedInteger]):
        def flatten(items: list[NestedInteger]):
            for item in items:
                if item.isInteger():
                    yield item.getInteger()
                else:
                    yield from flatten(item.getList())

        self.items = list(flatten(nestedList))
        self.current = 0

    def next(self) -> int:
        value = self.items[self.current]
        self.current += 1
        return value

    def hasNext(self) -> bool:
        return self.current < len(self.items)


# NestedIteratorStack: a lazy version that flattens only as far as the next
# integer. Go keeps a (list, index) frame per open list; a Python iterator
# already remembers its position, so the stack holds one iterator per open
# list. hasNext pops finished lists and steps into nested ones until it finds
# an integer, which it holds until next takes it.
# Time: O(n) over a full iteration, so O(1) amortized per call
# Space: O(d) for d levels of nesting
class NestedIteratorStack:
    def __init__(self, nestedList: list[NestedInteger]):
        self.stack = [iter(nestedList)]
        self.ready: int | None = None  # the next integer, once hasNext has found it

    def next(self) -> int:
        self.hasNext()  # LeetCode calls hasNext first, but next shouldn't rely on it
        value, self.ready = self.ready, None
        return value

    def hasNext(self) -> bool:
        while self.ready is None and self.stack:
            item = next(self.stack[-1], None)
            if item is None:
                self.stack.pop()  # this list is finished
            elif item.isInteger():
                self.ready = item.getInteger()
            else:
                self.stack.append(iter(item.getList()))
        return self.ready is not None
