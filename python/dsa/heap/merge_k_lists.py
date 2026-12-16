from dsa.types import ListNode

from typing import Optional
import heapq

"""
23. Merge k Sorted Lists
"""


class Solution:
    def mergeKLists(self, lists: list[Optional[ListNode]]) -> Optional[ListNode]:
        minHeap: list[tuple[int, int, ListNode]] = []
        for i, node in enumerate(lists):
            if node:
                heapq.heappush(minHeap, (node.val, i, node))

        dummy: ListNode = ListNode()
        cur = dummy
        while len(minHeap) > 0:
            _, i, top = heapq.heappop(minHeap)
            cur.next = top
            cur = cur.next
            if top.next:
                heapq.heappush(minHeap, (top.next.val, i, top.next))

        return dummy.next
