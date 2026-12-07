"""
LeetCode linked list problems: sort list

translated from go/dsa/linked_list/merge_sort.go
"""

from dsa.linked_list.linked_list import Solution as ListSolution
from dsa.types import ListNode


class Solution:
    """
    148. Sort List

    Top-down merge sort: cut the list at its middle with slow and fast
    pointers, sort each half, and merge the halves by relinking their nodes.
    divide_and_conquer/merge_sort.py has the same approach.

    Time: O(n log n)
    Space: O(log n) for the recursion
    translated from go/dsa/linked_list/merge_sort.go
    """

    def sortList(self, head: ListNode | None) -> ListNode | None:
        if head is None or head.next is None:
            return head
        slow, fast = head, head.next  # fast starts one ahead, so slow stops before the middle
        while fast and fast.next:
            slow, fast = slow.next, fast.next.next
        mid, slow.next = slow.next, None
        return ListSolution().mergeTwoLists(self.sortList(head), self.sortList(mid))

    # sortListBottomUp: LeetCode's follow-up, O(1) space. Merge runs of width
    # 1, 2, 4, … in passes over the list: each step cuts two runs off the
    # front of what is left, merges them with 21's mergeTwoLists, and appends
    # the result to the part already passed over. A pass whose run covers the
    # whole list is the last.
    # Time: O(n log n)
    # Space: O(1)
    def sortListBottomUp(self, head: ListNode | None) -> ListNode | None:
        def cut(run: ListNode | None, n: int) -> ListNode | None:
            """Detach the first n nodes of run and return the rest."""
            for _ in range(n - 1):
                if run is None:
                    return None
                run = run.next
            if run is None:
                return None
            rest, run.next = run.next, None
            return rest

        length, cur = 0, head
        while cur:
            length, cur = length + 1, cur.next
        merge = ListSolution().mergeTwoLists
        dummy = ListNode(0, head)
        width = 1
        while width < length:
            tail, rest = dummy, dummy.next
            while rest:
                left = rest
                right = cut(left, width)
                rest = cut(right, width)
                tail.next = merge(left, right)
                while tail.next:
                    tail = tail.next
            width *= 2
        return dummy.next
