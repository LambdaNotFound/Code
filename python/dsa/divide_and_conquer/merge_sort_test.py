"""
Unit tests for merge_sort.py — merge sort, LeetCode 148 and 109

148 has three versions: merge sort here and both quick sorts in quick_sort.py.
They share one table, as in Go's Test_sortListAllImpl.
"""

import random

import pytest

from dsa.divide_and_conquer import quick_sort
from dsa.divide_and_conquer.merge_sort import Solution, merge_sort
from dsa.types import ListNode, TreeNode
from dsa.utils import build_list, list_to_vals

SORT_LISTS = [
    pytest.param(Solution().sortList, id="merge_sort"),
    pytest.param(quick_sort.Solution().sortListQuickSort, id="quick_sort"),
    pytest.param(quick_sort.Solution().sortListSwapValues, id="swap_values_sort"),
]


@pytest.mark.parametrize("sort_list", SORT_LISTS)
@pytest.mark.parametrize("vals, want", [
    # same cases as Test_sortListAllImpl in go/dsa/divide_and_conquer/merge_sort_test.go
    ([4, 2, 1, 3],        [1, 2, 3, 4]),       # LeetCode example 1
    ([-1, 5, 3, 4, 0],    [-1, 0, 3, 4, 5]),   # LeetCode example 2
    ([],                  []),                 # LeetCode example 3
    ([7],                 [7]),
    ([2, 1],              [1, 2]),
    ([1, 2, 3, 4, 5],     [1, 2, 3, 4, 5]),
    ([5, 4, 3, 2, 1],     [1, 2, 3, 4, 5]),
    ([3, 1, 2, 1, 3],     [1, 1, 2, 3, 3]),
    ([2, 4, 2, 1, 3],     [1, 2, 2, 3, 4]),    # duplicates of the pivot
    ([4, 4, 4, 4],        [4, 4, 4, 4]),
    ([10, -3, 7, -1, 2],  [-3, -1, 2, 7, 10]),
])
def test_sort_list(sort_list, vals, want):
    assert list_to_vals(sort_list(build_list(vals))) == want


@pytest.mark.parametrize("sort_list", SORT_LISTS)
def test_sort_list_matches_sorting(sort_list):
    rng = random.Random(148)
    for _ in range(200):
        vals = [rng.randint(-5, 5) for _ in range(rng.randint(0, 40))]
        assert list_to_vals(sort_list(build_list(vals))) == sorted(vals), vals


@pytest.mark.parametrize("sort_list", SORT_LISTS)
def test_sort_list_largest_random_list(sort_list):
    # LeetCode's largest list: 5 × 10⁴ nodes with values in [-10⁵, 10⁵]
    rng = random.Random(5)
    vals = [rng.randint(-100_000, 100_000) for _ in range(50_000)]
    assert list_to_vals(sort_list(build_list(vals))) == sorted(vals)


def test_sort_list_largest_ordered_lists():
    # a sorted list is the quick sorts' O(n²) case and a run of equal values
    # is swap_values_sort's, so only the others take those at this size
    ascending = list(range(-25_000, 25_000))
    equal = [3] * 50_000
    merge = Solution().sortList
    assert list_to_vals(merge(build_list(ascending))) == ascending
    assert list_to_vals(merge(build_list(ascending[::-1]))) == ascending
    assert list_to_vals(merge(build_list(equal))) == equal
    assert list_to_vals(quick_sort.Solution().sortListQuickSort(build_list(equal))) == equal


@pytest.mark.parametrize("sort_list", SORT_LISTS)
def test_sort_list_sorted_input_passes_the_recursion_limit(sort_list):
    # sorted input nests Go's quick sorts one call per node; 1,500 nodes
    # would pass Python's recursion limit of 1,000
    for vals in (list(range(1_500)), list(range(1_500, 0, -1))):
        assert list_to_vals(sort_list(build_list(vals))) == sorted(vals)


@pytest.mark.parametrize("arr, want", [
    # same cases as Test_MergeSort in go/dsa/divide_and_conquer/merge_sort_test.go
    ([],                                [],),
    ([42],                              [42]),
    ([1, 2, 3, 4, 5],                   [1, 2, 3, 4, 5]),
    ([5, 4, 3, 2, 1],                   [1, 2, 3, 4, 5]),
    ([4, 2, 4, 1, 3, 2],                [1, 2, 2, 3, 4, 4]),
    ([7, 7, 7, 7],                      [7, 7, 7, 7]),
    ([-3, -1, -7, 2, 0],                [-7, -3, -1, 0, 2]),
    ([10, 1, 5, 8, 3, 2, 9, 4, 7, 6],   [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
])
def test_merge_sort(arr, want):
    before = arr[:]
    assert merge_sort(arr) == want
    assert arr == before  # the input is left as it was


def test_merge_sort_matches_sorting():
    rng = random.Random(10)
    for _ in range(200):
        arr = [rng.randint(-5, 5) for _ in range(rng.randint(0, 40))]
        assert merge_sort(arr) == sorted(arr), arr


def test_merge_is_stable():
    # equal ints look alike in a list, but nodes have identity: on a tie, the
    # first list's node must come first
    a, b = ListNode(2), ListNode(2)
    head = Solution._merge(a, b)
    assert head is a and head.next is b


def inorder(root: TreeNode | None) -> list[int]:
    return inorder(root.left) + [root.val] + inorder(root.right) if root else []


def balanced_height(root: TreeNode | None) -> int:
    """The tree's height, or -1 if some node's subtrees differ by more than one."""
    if root is None:
        return 0
    left, right = balanced_height(root.left), balanced_height(root.right)
    if left < 0 or right < 0 or abs(left - right) > 1:
        return -1
    return 1 + max(left, right)


def test_sorted_list_to_bst_shapes():
    # same cases as Test_sortedListToBST in go/dsa/divide_and_conquer/merge_sort_test.go
    to_bst = Solution().sortedListToBST
    assert to_bst(None) is None

    root = to_bst(build_list([5]))
    assert (root.val, root.left, root.right) == (5, None, None)

    root = to_bst(build_list([1, 2, 3]))
    assert (root.val, root.left.val, root.right.val) == (2, 1, 3)

    root = to_bst(build_list([1, 2]))  # upper middle: 2 is the root
    assert (root.val, root.left.val, root.right) == (2, 1, None)

    # LeetCode example 1: [-10,-3,0,5,9] → [0,-3,9,-10,null,5]
    root = to_bst(build_list([-10, -3, 0, 5, 9]))
    assert (root.val, root.left.val, root.left.left.val) == (0, -3, -10)
    assert (root.right.val, root.right.left.val) == (9, 5)


@pytest.mark.parametrize("n", range(65))
def test_sorted_list_to_bst_balanced_for_every_length(n):
    vals = [2 * i - n for i in range(n)]  # sorted, with negatives
    root = Solution().sortedListToBST(build_list(vals))
    assert inorder(root) == vals
    assert balanced_height(root) >= 0
