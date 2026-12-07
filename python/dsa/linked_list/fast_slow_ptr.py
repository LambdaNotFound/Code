"""
LeetCode linked list problems on fast and slow pointers: reorder list,
palindrome linked list

translated from go/dsa/linked_list/fast_slow_ptr.go
"""

from dsa.linked_list.linked_list import Solution as ListSolution
from dsa.types import ListNode


class Solution:
    """
    143. Reorder List

    L0 → Ln → L1 → Ln-1 → …: cut the list at its middle, reverse the second
    half, then interleave the halves.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/linked_list/fast_slow_ptr.go
    """

    def reorderList(self, head: ListNode | None) -> None:
        if head is None or head.next is None:
            return
        slow = fast = head  # Step 1: find the middle, and cut the list there
        while fast.next and fast.next.next:
            slow, fast = slow.next, fast.next.next
        second, slow.next = slow.next, None

        prev = None  # Step 2: reverse the second half
        while second:
            following = second.next
            second.next = prev
            prev, second = second, following

        front, back = head, prev  # Step 3: interleave, front from the head, back from the end
        while back:
            front_next, back_next = front.next, back.next
            front.next = back
            back.next = front_next
            front, back = front_next, back_next

    """
    234. Palindrome Linked List

    Reverse the second half in place with 206's reverseList and compare it
    with the first half, then reverse it back, so the caller gets its list
    back whole. The first half's last node keeps pointing at the middle node
    throughout, which is what lets the second reversal reconnect the halves.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/linked_list/fast_slow_ptr.go
    """

    def isPalindrome(self, head: ListNode | None) -> bool:
        slow = fast = head
        while fast and fast.next:
            slow, fast = slow.next, fast.next.next
        reverse = ListSolution().reverseList
        second_half = reverse(slow)
        palindrome = True
        left, right = head, second_half
        while right:
            if left.val != right.val:
                palindrome = False
                break
            left, right = left.next, right.next
        reverse(second_half)  # restore the caller's list
        return palindrome
