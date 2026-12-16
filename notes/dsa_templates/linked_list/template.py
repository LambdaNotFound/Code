"""Singly linked lists: in-place reversal, fast/slow pointers (middle and
cycle start), a fixed gap between two pointers, and merging behind a dummy
head.

Lines marked SLOT change from problem to problem.
"""


class ListNode:
    """LeetCode's singly linked list node."""

    def __init__(self, val: int = 0, next: "ListNode | None" = None):
        self.val = val
        self.next = next


def from_list(vals: list[int]) -> ListNode | None:
    """Build a list (test helper)."""
    dummy = tail = ListNode()
    for v in vals:
        tail.next = tail = ListNode(v)  # assigns left to right: tail.next first
    return dummy.next


def to_list(head: ListNode | None) -> list[int]:
    """Values in order (test helper)."""
    out = []
    while head:
        out.append(head.val)
        head = head.next
    return out


def reverse(head: ListNode | None) -> ListNode | None:
    """Reverse in place. 206, 92, 25, 234, 143.

    >>> to_list(reverse(from_list([1, 2, 3, 4, 5]))), to_list(reverse(None))
    ([5, 4, 3, 2, 1], [])
    """
    prev = None
    cur = head
    while cur:
        nxt = cur.next  # save it before the link is overwritten
        cur.next = prev
        prev, cur = cur, nxt
    return prev


def middle(head: ListNode | None) -> ListNode | None:
    """Middle node, the second of two for an even length. 876, 234, 143, 148.

    >>> middle(from_list([1, 2, 3, 4, 5])).val, middle(from_list([1, 2, 3, 4, 5, 6])).val
    (3, 4)
    """
    slow = fast = head
    while fast and fast.next:
        slow, fast = slow.next, fast.next.next
    return slow


def detect_cycle(head: ListNode | None) -> ListNode | None:
    """Node where a cycle begins, else None (Floyd). 141, 142, 287.

    >>> head = from_list([3, 2, 0, -4])
    >>> head.next.next.next.next = head.next
    >>> detect_cycle(head).val, detect_cycle(from_list([1, 2]))
    (2, None)
    """
    slow = fast = head
    while fast and fast.next:
        slow, fast = slow.next, fast.next.next
        if slow is fast:
            p = head
            while p is not slow:
                p, slow = p.next, slow.next
            return slow
    return None


def remove_nth_from_end(head: ListNode | None, n: int) -> ListNode | None:
    """Remove the nth node from the end in one pass; lead runs n + 1 ahead. 19, 61.

    >>> to_list(remove_nth_from_end(from_list([1, 2, 3, 4, 5]), 2)), to_list(remove_nth_from_end(from_list([1]), 1))
    ([1, 2, 3, 5], [])
    """
    dummy = ListNode(0, head)
    lead = trail = dummy
    for _ in range(n + 1):  # SLOT: the gap
        lead = lead.next
    while lead:
        lead, trail = lead.next, trail.next
    trail.next = trail.next.next
    return dummy.next


def merge_two(a: ListNode | None, b: ListNode | None) -> ListNode | None:
    """Merge two sorted lists behind a dummy head. 21, 23, 2, 328, 86.

    >>> to_list(merge_two(from_list([1, 2, 4]), from_list([1, 3, 4])))
    [1, 1, 2, 3, 4, 4]
    """
    dummy = tail = ListNode()
    while a and b:
        if a.val <= b.val:  # SLOT: which node goes next
            tail.next, a = a, a.next
        else:
            tail.next, b = b, b.next
        tail = tail.next
    tail.next = a or b
    return dummy.next
