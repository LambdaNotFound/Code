"""
LeetCode linked list problems: merge two lists, reverse, swap pairs, reverse
in k-groups, remove the nth from the end, cycle, middle, copy with random
pointers, rotate, add two numbers, odd-even

translated from go/dsa/linked_list/linked_list.go
"""

from dsa.types import ListNode


class Node:
    """LeetCode's node for 138: a value, the next node and a random node."""

    def __init__(self, x: int, next: "Node | None" = None, random: "Node | None" = None):
        self.val = int(x)
        self.next = next
        self.random = random


class Solution:
    """
    21. Merge Two Sorted Lists

    Link the smaller head onto a dummy node's tail until one list runs out,
    then attach the rest of the other. heap/merge_k_lists.py merges k lists.

    Time: O(m + n)
    Space: O(1)
    translated from go/dsa/linked_list/linked_list.go
    """

    def mergeTwoLists(self, list1: ListNode | None, list2: ListNode | None) -> ListNode | None:
        dummy = tail = ListNode()
        while list1 and list2:
            if list1.val < list2.val:
                tail.next, list1 = list1, list1.next
            else:
                tail.next, list2 = list2, list2.next
            tail = tail.next
        tail.next = list1 or list2
        return dummy.next

    """
    206. Reverse Linked List

    Walk the list once, pointing each node back at the one before it.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/linked_list/linked_list.go
    """

    def reverseList(self, head: ListNode | None) -> ListNode | None:
        prev = None
        while head:
            following = head.next
            head.next = prev
            prev, head = head, following
        return prev

    # reverseListRecursive: reverse everything after head, whose first node,
    # tail, becomes the reversed part's last; then hang head after tail.
    # One frame per node, and Python's default limit of 1000 frames is below
    # LeetCode's 5000 nodes, so this one is for short lists.
    # Time: O(n)
    # Space: O(n) for the recursion
    def reverseListRecursive(self, head: ListNode | None) -> ListNode | None:
        if head is None or head.next is None:
            return head
        tail = head.next
        new_head = self.reverseListRecursive(tail)
        head.next = None
        tail.next = head
        return new_head

    """
    24. Swap Nodes in Pairs

    pre is the node before the pair, a dummy at first. Each swap relinks

        pre -> new_tail -> new_head -> rest
    into
        pre -> new_head -> new_tail -> rest

    and pre moves on to new_tail, now the pair's second node.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/linked_list/linked_list.go
    """

    def swapPairs(self, head: ListNode | None) -> ListNode | None:
        dummy = pre = ListNode(0, head)
        while pre.next and pre.next.next:
            new_tail, new_head = pre.next, pre.next.next
            new_tail.next = new_head.next
            new_head.next = new_tail
            pre.next = new_head
            pre = new_tail
        return dummy.next

    """
    25. Reverse Nodes in k-Group

    Count the nodes, then reverse each of the count // k full groups in place:
    the group's first node stays put while each node after it moves to the
    group's front, right after prev. A last group shorter than k stays as it
    is.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/linked_list/linked_list.go
    """

    def reverseKGroup(self, head: ListNode | None, k: int) -> ListNode | None:
        count, cur = 0, head
        while cur:
            count, cur = count + 1, cur.next
        dummy = prev = ListNode(0, head)
        for _ in range(count // k):
            first = prev.next
            for _ in range(k - 1):
                moving = first.next
                first.next = moving.next
                moving.next = prev.next
                prev.next = moving
            prev = first
        return dummy.next

    """
    19. Remove Nth Node From End of List

    fast starts n nodes ahead, so when it runs off the end, slow is the nth
    node from the end and pre the node before it, the dummy when slow is the
    head.

    Time: O(L), one pass
    Space: O(1)
    translated from go/dsa/linked_list/linked_list.go
    """

    def removeNthFromEnd(self, head: ListNode | None, n: int) -> ListNode | None:
        fast = slow = head
        for _ in range(n):
            fast = fast.next
        dummy = pre = ListNode(0, head)
        while fast:
            fast, pre, slow = fast.next, slow, slow.next
        pre.next = slow.next
        return dummy.next

    """
    141. Linked List Cycle

    if there is a loop and the faster pointer is approaching the
    slow pointer, there can only be 2 cases:
        1. the faster pointer is 1 step behind the slow pointer
        2. the faster pointer is 2 step behind the slow pointer

    in case 1, faster pointer will meet slow pointer in next step
    in case 2, it will reduces to case 1 in next step

    Time: O(n)
    Space: O(1)
    translated from go/dsa/linked_list/linked_list.go
    """

    def hasCycle(self, head: ListNode | None) -> bool:
        fast = slow = head
        while fast and fast.next:
            fast, slow = fast.next.next, slow.next
            if fast is slow:
                return True
        return False

    """
    876. Middle of the Linked List

    fast moves two nodes for each one slow moves, so slow is halfway when fast
    reaches the end: the second middle on an even length, as LeetCode asks.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/linked_list/linked_list.go
    """

    def middleNode(self, head: ListNode | None) -> ListNode | None:
        fast = slow = head
        while fast and fast.next:
            fast, slow = fast.next.next, slow.next
        return slow

    """
    138. Copy List with Random Pointer

    1. Hash map from each node to its copy: O(n) time and O(n) space;
       copyRandomListHashMap below.
    2. In-place weaving: put each copy right after its original, so an
       original's random.next is its random node's copy. Set the copies'
       random pointers that way, then unweave the two lists, which leaves the
       input as it was.

    Time: O(n)
    Space: O(1) beyond the copies
    translated from go/dsa/linked_list/linked_list.go
    """

    def copyRandomList(self, head: Node | None) -> Node | None:
        cur = head
        while cur:  # weave each copy in after its original
            cur.next = Node(cur.val, cur.next)
            cur = cur.next.next
        cur = head
        while cur:  # set the copies' random pointers before unweaving
            if cur.random:
                cur.next.random = cur.random.next
            cur = cur.next.next
        dummy = tail = Node(0)
        cur = head
        while cur:  # unweave: the copies into their own list, the originals as they were
            tail.next = cur.next
            tail = tail.next
            cur.next = tail.next
            cur = cur.next
        return dummy.next

    # copyRandomListHashMap: map each node to a new copy in one pass, then set
    # each copy's next and random through the map in a second. None maps to
    # None, so neither pointer needs a check.
    # Time: O(n)
    # Space: O(n) for the map
    def copyRandomListHashMap(self, head: Node | None) -> Node | None:
        copies: dict[Node | None, Node | None] = {None: None}
        cur = head
        while cur:
            copies[cur] = Node(cur.val)
            cur = cur.next
        cur = head
        while cur:
            copies[cur].next = copies[cur.next]
            copies[cur].random = copies[cur.random]
            cur = cur.next
        return copies[head]

    """
    61. Rotate List

    One pass finds the length and the tail. Rotating by k moves the last
    k % length nodes to the front: cut before node length - k % length, and
    hang the old head after the old tail.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/linked_list/linked_list.go
    """

    def rotateRight(self, head: ListNode | None, k: int) -> ListNode | None:
        if head is None:
            return head
        length, tail = 1, head
        while tail.next:
            length, tail = length + 1, tail.next
        offset = length - k % length
        if offset == length:
            return head
        cur = head
        for _ in range(offset - 1):
            cur = cur.next
        new_head, cur.next = cur.next, None
        tail.next = head
        return new_head

    """
    2. Add Two Numbers

    The lists hold the digits lowest first, so add them as on paper, from the
    front, carrying into the next node; a carry left at the end adds a node.

    Time: O(max(m, n))
    Space: O(1) beyond the answer
    translated from go/dsa/linked_list/linked_list.go
    """

    def addTwoNumbers(self, l1: ListNode | None, l2: ListNode | None) -> ListNode | None:
        dummy = tail = ListNode()
        carry = 0
        while l1 or l2 or carry:
            total = carry + (l1.val if l1 else 0) + (l2.val if l2 else 0)
            carry, digit = divmod(total, 10)
            tail.next = ListNode(digit)
            tail = tail.next
            l1 = l1.next if l1 else None
            l2 = l2.next if l2 else None
        return dummy.next

    """
    328. Odd Even Linked List

    Unlink the nodes into an odd-position list and an even-position list, each
    behind a dummy, then hang the even list after the odd list's last node.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/linked_list/linked_list.go
    """

    def oddEvenList(self, head: ListNode | None) -> ListNode | None:
        if head is None or head.next is None:
            return head
        odd_dummy, even_dummy = ListNode(), ListNode()
        odd_tail, even_tail = odd_dummy, even_dummy
        cur = head
        while cur and cur.next:
            following = cur.next
            cur.next = following.next  # the odd nodes stay linked through here
            following.next = None
            odd_tail.next = cur
            odd_tail = cur
            cur = cur.next
            even_tail.next = following
            even_tail = following
        if cur:  # odd count: cur is the last odd node
            cur.next = even_dummy.next
        else:
            odd_tail.next = even_dummy.next
        return odd_dummy.next

    # oddEvenListClaude: the same split without dummies. odd and even walk the
    # list in step, each skipping over the other's next node.
    # Time: O(n)
    # Space: O(1)
    def oddEvenListClaude(self, head: ListNode | None) -> ListNode | None:
        if head is None or head.next is None:
            return head
        odd, even = head, head.next
        even_head = even
        while even and even.next:
            odd.next = even.next
            odd = odd.next
            even.next = odd.next
            even = even.next
        odd.next = even_head
        return head
