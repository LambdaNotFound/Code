"""
Quick sort on a list and on a linked list (148. Sort List)

Go's quick sorts recurse into both sides of each pivot, so sorted input nests
one call per element. Python allows about 1,000 nested calls, so every quick
sort here keeps its own stack of ranges instead.

translated from go/dsa/divide_and_conquer/quick_sort.go
"""

from dsa.types import ListNode


def quick_sort(arr: list[int], start: int, end: int) -> None:
    """
    Quick sort on a list; not a LeetCode problem

                  partition(start, end)
                  /          |         \\
    [less than pivot... ], pivot, [greater than pivot... ]

    Lomuto partition: j walks the range while i marks the end of the block
    smaller than the pivot; the pivot is then swapped in at i. Sorts
    arr[start..end] in place.

    Time: O(n log n) on average, O(n²) worst case, as on sorted input with the
    last element as pivot
    Space: O(log n) for the stack on average, O(n) worst case
    translated from go/dsa/divide_and_conquer/quick_sort.go (quickSort)
    """
    ranges = [(start, end)]
    while ranges:
        low, high = ranges.pop()
        if low < high:
            pivot = partition_last(arr, low, high)
            ranges.append((low, pivot - 1))
            ranges.append((pivot + 1, high))


def partition_last(arr: list[int], low: int, high: int) -> int:
    """
    Partitions arr[low..high] around its last element, smaller values first,
    and returns the pivot's final index.
    """
    i = low  # arr[low..i) < pivot
    for j in range(low, high):
        if arr[j] < arr[high]:  # `<=` works too, putting equal values first
            arr[i], arr[j] = arr[j], arr[i]
            i += 1
    arr[i], arr[high] = arr[high], arr[i]
    return i


def partition_last_desc(arr: list[int], low: int, high: int) -> int:
    """partition_last with larger values first, for a descending sort."""
    i = low  # arr[low..i) > pivot
    for j in range(low, high):
        if arr[j] > arr[high]:  # `>=` works too
            arr[i], arr[j] = arr[j], arr[i]
            i += 1
    arr[i], arr[high] = arr[high], arr[i]
    return i


def partition_first(arr: list[int], low: int, high: int) -> int:
    """
    Partitions arr[low..high] around its first element, values no larger
    than it first, and returns the pivot's final index.
    """
    i = low + 1  # arr[low+1..i) <= pivot
    for j in range(low + 1, high + 1):
        if arr[j] <= arr[low]:
            arr[i], arr[j] = arr[j], arr[i]
            i += 1
    arr[low], arr[i - 1] = arr[i - 1], arr[low]
    return i - 1


def partition_first_desc(arr: list[int], low: int, high: int) -> int:
    """partition_first with larger values first, for a descending sort."""
    i = low + 1  # arr[low+1..i) > pivot
    for j in range(low + 1, high + 1):
        if arr[j] > arr[low]:
            arr[i], arr[j] = arr[j], arr[i]
            i += 1
    arr[low], arr[i - 1] = arr[i - 1], arr[low]
    return i - 1


class Solution:
    """
    Quick sort on a linked list

    148. Sort List

    The head node is the pivot. Relink every node into one of three lists,
    less than, equal to and greater than the pivot; the equal list keeps a run
    of equal values from being split one node at a time. Go sorts the outer
    two lists recursively and joins all three. Here a stack holds the lists
    still to sort and the sorted runs between them: pushing greater, then
    equal, then less pops less first, and everything less produces is popped
    before equal, so the runs come off the stack in sorted order and are
    appended to the result.

    Time: O(n log n) on average; O(n²) on a sorted list, where the head pivot
    splits off one node per pass
    Space: O(log n) for the stack on average, O(n) on a sorted list
    translated from go/dsa/divide_and_conquer/quick_sort.go
    """

    def sortListQuickSort(self, head: ListNode | None) -> ListNode | None:
        dummy = out = ListNode()  # out: the last node of the sorted result
        # (first, last): an unsorted list while last is None, else a sorted run
        stack: list[tuple[ListNode | None, ListNode | None]] = [(head, None)]
        while stack:
            first, last = stack.pop()
            if first is None:
                continue
            if last is None and first.next is None:
                last = first  # one node is a sorted run
            if last is not None:
                out.next, out = first, last
                continue

            pivot = first.val
            less, equal, greater = ListNode(), ListNode(), ListNode()
            tails = [less, equal, greater]
            node = first
            while node:
                side = 0 if node.val < pivot else 2 if node.val > pivot else 1
                tails[side].next = node
                tails[side] = node
                node = node.next
            tails[0].next = tails[2].next = None
            stack.append((greater.next, None))
            stack.append((equal.next, tails[1]))
            stack.append((less.next, None))
        out.next = None
        return dummy.next

    # sortListSwapValues: quick sort that leaves every node where it is and
    # swaps values instead. A range is the nodes from first up to end, end
    # excluded, and its first value is the pivot. Equal values all land on one
    # side, so a run of them costs O(n²) here, as does a sorted list.
    # Time: O(n log n) on average, O(n²) on a sorted list or a run of equal values
    # Space: O(log n) for the stack on average, O(n) worst case
    def sortListSwapValues(self, head: ListNode | None) -> ListNode | None:
        ranges: list[tuple[ListNode | None, ListNode | None]] = [(head, None)]
        while ranges:
            first, end = ranges.pop()
            if first is end or first.next is end:
                continue  # zero nodes or one
            pivot = self._partition_values(first, end)
            ranges.append((first, pivot))
            ranges.append((pivot.next, end))
        return head

    @staticmethod
    def _partition_values(head: ListNode, end: ListNode | None) -> ListNode:
        """
        Partitions the values of the nodes from head up to end, end excluded,
        around head's value, and returns the node where that value lands:
        smaller values before it, the rest after it.
        """
        pivot = head.val
        last = head  # the last node holding a value smaller than pivot, or head
        cur = head.next
        while cur is not end:
            if cur.val < pivot:
                last = last.next
                last.val, cur.val = cur.val, last.val
            cur = cur.next
        head.val, last.val = last.val, head.val
        return last
