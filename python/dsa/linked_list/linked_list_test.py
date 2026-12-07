"""
Unit tests for linked_list.py — LeetCode 21, 206, 24, 25, 19, 141, 876, 138,
61, 2, 328
"""

import random

import pytest

from dsa.linked_list.linked_list import Node, Solution
from dsa.types import ListNode
from dsa.utils import build_list, list_to_vals


@pytest.mark.parametrize("l1, l2, want", [
    # same cases as Test_mergeTwoLists in go/dsa/linked_list/linked_list_test.go
    ([1, 3, 5, 7], [2, 4, 6, 8], [1, 2, 3, 4, 5, 6, 7, 8]),
    ([], [1, 2, 3], [1, 2, 3]),
    ([1, 2, 3], [], [1, 2, 3]),
    ([], [], []),
    ([1, 2], [3, 4, 5, 6], [1, 2, 3, 4, 5, 6]),
    ([1, 1, 2], [1, 2, 3], [1, 1, 1, 2, 2, 3]),
])
def test_merge_two_lists(l1, l2, want):
    assert list_to_vals(Solution().mergeTwoLists(build_list(l1), build_list(l2))) == want


@pytest.mark.parametrize("method", ["reverseList", "reverseListRecursive"])
@pytest.mark.parametrize("vals, want", [
    # same cases as Test_reverseList in go/dsa/linked_list/linked_list_test.go
    ([1, 2, 3, 4, 5], [5, 4, 3, 2, 1]),
    ([1], [1]),
    ([1, 2], [2, 1]),
    ([], []),
])
def test_reverse_list(method, vals, want):
    assert list_to_vals(getattr(Solution(), method)(build_list(vals))) == want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_swapPairs in go/dsa/linked_list/linked_list_test.go
    ([1, 2, 3, 4], [2, 1, 4, 3]),
    ([1, 2, 3], [2, 1, 3]),
    ([1], [1]),
    ([], []),
    ([1, 2], [2, 1]),
])
def test_swap_pairs(vals, want):
    assert list_to_vals(Solution().swapPairs(build_list(vals))) == want


@pytest.mark.parametrize("vals, k, want", [
    # same cases as Test_reverseKGroup in go/dsa/linked_list/linked_list_test.go
    ([1, 2, 3, 4, 5], 2, [2, 1, 4, 3, 5]),
    ([1, 2, 3, 4, 5], 3, [3, 2, 1, 4, 5]),
    ([1, 2, 3], 1, [1, 2, 3]),
    ([1, 2, 3, 4], 4, [4, 3, 2, 1]),
    ([1], 1, [1]),
])
def test_reverse_k_group(vals, k, want):
    assert list_to_vals(Solution().reverseKGroup(build_list(vals), k)) == want


@pytest.mark.parametrize("vals, n, want", [
    # same cases as Test_removeNthFromEnd in go/dsa/linked_list/linked_list_test.go
    ([1, 2, 3, 4, 5], 1, [1, 2, 3, 4]),
    ([1, 2, 3, 4, 5], 5, [2, 3, 4, 5]),
    ([1, 2, 3, 4, 5], 3, [1, 2, 4, 5]),
    ([1], 1, []),
    ([1, 2], 2, [2]),
    ([1, 2], 1, [1]),
])
def test_remove_nth_from_end(vals, n, want):
    assert list_to_vals(Solution().removeNthFromEnd(build_list(vals), n)) == want


def list_with_cycle(vals: list[int], pos: int) -> ListNode | None:
    """A list whose tail links back to node pos, or to nothing when pos is -1."""
    nodes = [ListNode(v) for v in vals]
    for a, b in zip(nodes, nodes[1:]):
        a.next = b
    if nodes and pos >= 0:
        nodes[-1].next = nodes[pos]
    return nodes[0] if nodes else None


@pytest.mark.parametrize("vals, pos, want", [
    # same cases as Test_hasCycle in go/dsa/linked_list/linked_list_test.go
    ([1, 2, 3], -1, False),
    ([1, 2], 0, True),
    ([1, 2, 3, 4], 1, True),
    ([1], -1, False),
    ([1], 0, True),
])
def test_has_cycle(vals, pos, want):
    assert Solution().hasCycle(list_with_cycle(vals, pos)) is want


@pytest.mark.parametrize("vals, want", [
    # same cases as Test_middleNode in go/dsa/linked_list/linked_list_test.go
    ([1, 2, 3, 4, 5], [3, 4, 5]),
    ([1, 2, 3, 4, 5, 6], [4, 5, 6]),
    ([1], [1]),
    ([1, 2], [2]),
])
def test_middle_node(vals, want):
    assert list_to_vals(Solution().middleNode(build_list(vals))) == want


def build_random_list(spec: list[tuple[int, int | None]]) -> Node | None:
    """Nodes from (val, random index or None) pairs, LeetCode's input form."""
    nodes = [Node(val) for val, _ in spec]
    for a, b in zip(nodes, nodes[1:]):
        a.next = b
    for node, (_, j) in zip(nodes, spec):
        node.random = nodes[j] if j is not None else None
    return nodes[0] if nodes else None


def random_list_shape(head: Node | None) -> list[tuple[int, int | None]]:
    """Each node's value and its random's position: build_random_list's input back."""
    nodes = []
    while head:
        nodes.append(head)
        head = head.next
    at = {id(node): i for i, node in enumerate(nodes)}
    return [(node.val, at[id(node.random)] if node.random else None) for node in nodes]


def assert_deep_copy(head: Node | None, got: Node | None) -> None:
    originals = set()
    cur = head
    while cur:
        originals.add(id(cur))
        cur = cur.next
    cur = got
    while cur:
        assert id(cur) not in originals, "a node is shared"
        assert cur.random is None or id(cur.random) not in originals, "a random points into the original"
        cur = cur.next


COPY_METHODS = ["copyRandomList", "copyRandomListHashMap"]


@pytest.mark.parametrize("method", COPY_METHODS)
@pytest.mark.parametrize("spec", [
    # same cases as Test_copyRandomList in go/dsa/linked_list/linked_list_test.go
    [],
    [(1, None)],
    [(1, None), (2, None)],
    [(1, 1), (2, None)],
    [(1, None), (2, None), (3, 0)],
    [(1, 0)],
    [(7, None), (13, 0), (11, 4), (10, 2), (1, 0)],
])
def test_copy_random_list(method, spec):
    head = build_random_list(spec)
    got = getattr(Solution(), method)(head)
    assert random_list_shape(got) == spec
    assert random_list_shape(head) == spec, "the input changed"
    assert_deep_copy(head, got)


@pytest.mark.parametrize("vals, k, want", [
    # same cases as Test_rotateRight in go/dsa/linked_list/linked_list_test.go
    ([1, 2, 3, 4, 5], 2, [4, 5, 1, 2, 3]),
    ([1, 2, 3], 0, [1, 2, 3]),
    ([1, 2, 3], 3, [1, 2, 3]),
    ([1, 2, 3], 5, [2, 3, 1]),
    ([1], 10, [1]),
    ([], 3, []),
    ([1, 2], 1, [2, 1]),
])
def test_rotate_right(vals, k, want):
    assert list_to_vals(Solution().rotateRight(build_list(vals), k)) == want


@pytest.mark.parametrize("l1, l2, want", [
    # same cases as Test_addTwoNumbers in go/dsa/linked_list/linked_list_test.go
    ([1, 2, 3], [4, 5, 6], [5, 7, 9]),
    ([9, 9, 9], [1], [0, 0, 0, 1]),
    ([5], [5], [0, 1]),
    ([2, 4, 3], [5, 6, 4], [7, 0, 8]),
    ([0], [0], [0]),
    ([1], [9, 9], [0, 0, 1]),
])
def test_add_two_numbers(l1, l2, want):
    assert list_to_vals(Solution().addTwoNumbers(build_list(l1), build_list(l2))) == want


@pytest.mark.parametrize("method", ["oddEvenList", "oddEvenListClaude"])
@pytest.mark.parametrize("vals, want", [
    # same cases as Test_oddEvenList in go/dsa/linked_list/linked_list_test.go
    ([1, 2, 3, 4, 5], [1, 3, 5, 2, 4]),
    ([2, 1, 3, 5], [2, 3, 1, 5]),
    ([1], [1]),
    ([1, 2], [1, 2]),
    ([1, 2, 3], [1, 3, 2]),
])
def test_odd_even_list(method, vals, want):
    assert list_to_vals(getattr(Solution(), method)(build_list(vals))) == want


def test_matches_list_operations():
    # each function against the same change made to a plain list
    rng = random.Random(206)
    s = Solution()
    for _ in range(300):
        vals = [rng.randint(0, 9) for _ in range(rng.randint(0, 12))]
        n = len(vals)
        assert list_to_vals(s.reverseList(build_list(vals))) == vals[::-1]
        assert list_to_vals(s.reverseListRecursive(build_list(vals))) == vals[::-1]

        swapped = vals[:]
        swapped[0:n - n % 2:2], swapped[1:n - n % 2:2] = vals[1:n - n % 2:2], vals[0:n - n % 2:2]
        assert list_to_vals(s.swapPairs(build_list(vals))) == swapped, vals

        k = rng.randint(1, 30)
        rotated = vals[n - k % n:] + vals[:n - k % n] if n else []
        assert list_to_vals(s.rotateRight(build_list(vals), k)) == rotated, (vals, k)

        assert list_to_vals(s.oddEvenList(build_list(vals))) == vals[0::2] + vals[1::2]
        assert list_to_vals(s.oddEvenListClaude(build_list(vals))) == vals[0::2] + vals[1::2]

        if not n:
            continue  # 25, 19 and 876 promise at least one node
        k = rng.randint(1, n)
        grouped = [v for i in range(0, n - n % k, k) for v in vals[i:i + k][::-1]] + vals[n - n % k:]
        assert list_to_vals(s.reverseKGroup(build_list(vals), k)) == grouped, (vals, k)

        from_end = rng.randint(1, n)
        assert list_to_vals(s.removeNthFromEnd(build_list(vals), from_end)) == vals[:n - from_end] + vals[n - from_end + 1:]

        assert list_to_vals(s.middleNode(build_list(vals))) == vals[n // 2:]


def test_merge_two_lists_matches_sorting():
    rng = random.Random(21)
    for _ in range(300):
        a = sorted(rng.randint(0, 9) for _ in range(rng.randint(0, 8)))
        b = sorted(rng.randint(0, 9) for _ in range(rng.randint(0, 8)))
        assert list_to_vals(Solution().mergeTwoLists(build_list(a), build_list(b))) == sorted(a + b)


def digits_of(number: int) -> list[int]:
    """A number's digits, lowest first, as 2 stores them."""
    return [int(d) for d in reversed(str(number))]


def test_add_two_numbers_matches_int():
    rng = random.Random(2)
    for _ in range(300):
        a, b = rng.randrange(10 ** rng.randint(1, 30)), rng.randrange(10 ** rng.randint(1, 30))
        got = Solution().addTwoNumbers(build_list(digits_of(a)), build_list(digits_of(b)))
        assert list_to_vals(got) == digits_of(a + b), (a, b)
    # LeetCode's longest numbers, 100 digits: 10¹⁰⁰ - 1 plus 1
    assert list_to_vals(Solution().addTwoNumbers(build_list([9] * 100), build_list([1]))) == [0] * 100 + [1]


def test_has_cycle_random():
    rng = random.Random(141)
    for _ in range(300):
        n = rng.randint(0, 11)
        pos = rng.randrange(n) if n and rng.random() < 0.5 else -1
        assert Solution().hasCycle(list_with_cycle(list(range(n)), pos)) is (pos != -1), (n, pos)


@pytest.mark.parametrize("method", COPY_METHODS)
def test_copy_random_list_random(method):
    rng = random.Random(138)
    for _ in range(300):
        n = rng.randint(0, 11)
        spec = [(rng.randint(0, 4), rng.choice([None, *range(n)])) for _ in range(n)]
        head = build_random_list(spec)
        got = getattr(Solution(), method)(head)
        assert random_list_shape(got) == spec
        assert random_list_shape(head) == spec, "the input changed"
        assert_deep_copy(head, got)


def test_largest_inputs():
    # 206: LeetCode's 5000 nodes, iterative only (see reverseListRecursive)
    vals = list(range(5000))
    assert list_to_vals(Solution().reverseList(build_list(vals))) == vals[::-1]
    # 138: LeetCode's 1000 nodes, each random aimed at its mirror
    spec = [(i, 999 - i) for i in range(1000)]
    for method in COPY_METHODS:
        assert random_list_shape(getattr(Solution(), method)(build_random_list(spec))) == spec
