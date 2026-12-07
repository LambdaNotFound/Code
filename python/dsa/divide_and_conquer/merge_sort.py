"""
LeetCode divide and conquer problems: merge sort, sort list, and sorted list
to BST

translated from go/dsa/divide_and_conquer/merge_sort.go
"""

from dsa.types import ListNode, TreeNode


def merge_sort(arr: list[int]) -> list[int]:
    """
    Merge sort on a list; not a LeetCode problem

    Sort each half, then merge the two sorted halves. The merge takes from the
    left half on ties, which keeps equal values in their input order: the sort
    is stable. It returns a new list and leaves arr as it was; slicing copies,
    so unlike Go's version even a list of 0 or 1 elements comes back as a copy.

    Time: O(n log n)
    Space: O(n) for the merged lists, plus O(log n) for the recursion
    translated from go/dsa/divide_and_conquer/merge_sort.go (MergeSort)
    """
    if len(arr) <= 1:
        return arr[:]
    mid = len(arr) // 2
    return _merge_lists(merge_sort(arr[:mid]), merge_sort(arr[mid:]))


def _merge_lists(left: list[int], right: list[int]) -> list[int]:
    """Combines two sorted lists into a new one, taking from left on ties."""
    result = []
    i = j = 0
    while i < len(left) and j < len(right):
        if left[i] <= right[j]:
            result.append(left[i])
            i += 1
        else:
            result.append(right[j])
            j += 1
    result += left[i:]  # leftovers: at most one of these is non-empty
    result += right[j:]
    return result


class Solution:
    """
    148. Sort List

    Given the head of a linked list, return the list after sorting it in
    ascending order.

    Top-down merge sort: cut the list at its middle with slow and fast
    pointers, sort each half, and merge the halves by relinking their nodes.
    The recursion is only log n deep, about 16 levels for LeetCode's
    5 × 10⁴ nodes.

    Time: O(n log n)
    Space: O(log n) for the recursion. LeetCode's follow-up asks for O(1)
    space, which takes a bottom-up merge sort.
    translated from go/dsa/divide_and_conquer/merge_sort.go
    """

    def sortList(self, head: ListNode | None) -> ListNode | None:
        if head is None or head.next is None:
            return head

        slow, fast = head, head.next
        while fast.next and fast.next.next:
            slow, fast = slow.next, fast.next.next
        mid, slow.next = slow.next, None  # cut the list after slow

        return self._merge(self.sortList(head), self.sortList(mid))

    @staticmethod
    def _merge(first: ListNode | None, second: ListNode | None) -> ListNode | None:
        """Relinks two sorted lists into one, taking from first on ties."""
        dummy = cur = ListNode()
        while first and second:
            if first.val <= second.val:
                cur.next, first = first, first.next
            else:
                cur.next, second = second, second.next
            cur = cur.next
        cur.next = first or second
        return dummy.next

    """
    109. Convert Sorted List to Binary Search Tree

    Given the head of a singly linked list whose elements are sorted in
    ascending order, convert it to a height-balanced binary search tree.

    The middle node is the root; the nodes before it build the left subtree
    and the nodes after it the right one. Slow and fast pointers find the
    middle, and the list is cut there, so the input list does not survive.

    Time: O(n log n), since finding the middle walks half of every sublist on
    each of the log n levels
    Space: O(log n) for the recursion
    translated from go/dsa/divide_and_conquer/merge_sort.go
    """

    def sortedListToBST(self, head: ListNode | None) -> TreeNode | None:
        if head is None:
            return None
        if head.next is None:
            return TreeNode(head.val)

        slow, fast = head, head.next
        while fast.next and fast.next.next:
            slow, fast = slow.next, fast.next.next
        mid, slow.next = slow.next, None  # cut the list before the middle

        return TreeNode(
            mid.val,
            self.sortedListToBST(head),
            self.sortedListToBST(mid.next),
        )
