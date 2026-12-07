package divideandconquer

import . "gocode/dsa/types"

/**
 * Quick sort on a slice
 *
 *               partition(start, end)
 *               /          |         \
 * [less than pivot... ], pivot, [greater than pivot... ]
 *
 * Lomuto partition: j walks the range while i marks the end of the block
 * smaller than the pivot; the pivot is then swapped in at i.
 *
 * Time: O(n log n) on average, O(n²) worst case, as on sorted input with the
 * last element as pivot
 * Space: O(log n) for the recursion on average, O(n) worst case
 */
func quickSort(arr []int, start, end int) {
	if start < end {
		pivotIdx := partitionLast(arr, start, end)
		quickSort(arr, start, pivotIdx-1)
		quickSort(arr, pivotIdx+1, end)
	}
}

// partitionLast partitions arr[low..high] around its last element, smaller
// values first, and returns the pivot's final index.
func partitionLast(arr []int, low, high int) int {
	i := low // arr[low..i) < pivot
	for j := low; j < high; j++ {
		if arr[j] < arr[high] { // `<=` works too, putting equal values first
			arr[i], arr[j] = arr[j], arr[i]
			i++
		}
	}

	arr[i], arr[high] = arr[high], arr[i]
	return i
}

// partitionLastDesc: partitionLast with larger values first, for a
// descending sort.
func partitionLastDesc(arr []int, low, high int) int {
	i := low // arr[low..i) > pivot
	for j := low; j < high; j++ {
		if arr[j] > arr[high] { // `>=` works too
			arr[i], arr[j] = arr[j], arr[i]
			i++
		}
	}

	arr[i], arr[high] = arr[high], arr[i]
	return i
}

// partitionFirst partitions arr[low..high] around its first element, values
// no larger than it first, and returns the pivot's final index.
func partitionFirst(arr []int, low, high int) int {
	i := low + 1 // arr[low+1..i) <= pivot
	for j := i; j <= high; j++ {
		if arr[j] <= arr[low] {
			arr[i], arr[j] = arr[j], arr[i]
			i++
		}
	}

	arr[low], arr[i-1] = arr[i-1], arr[low]
	return i - 1
}

// partitionFirstDesc: partitionFirst with larger values first, for a
// descending sort.
func partitionFirstDesc(arr []int, low, high int) int {
	i := low + 1 // arr[low+1..i) > pivot
	for j := i; j <= high; j++ {
		if arr[j] > arr[low] {
			arr[i], arr[j] = arr[j], arr[i]
			i++
		}
	}

	arr[low], arr[i-1] = arr[i-1], arr[low]
	return i - 1
}

/**
 * Quick sort on a linked list
 *
 * 148. Sort List
 *
 * The head node is the pivot. Relink every node into one of three lists,
 * less than, equal to and greater than the pivot, sort the outer two, and
 * join all three. The equal list keeps a run of equal values from being
 * split one node at a time.
 *
 * Time: O(n log n) on average; O(n²) on a sorted list, where the head pivot
 * splits off one node per level (about 2 s for 5 × 10⁴ nodes, LeetCode's
 * largest list)
 * Space: O(log n) for the recursion on average, O(n) on a sorted list
 */
func sortListQuickSort(head *ListNode) *ListNode {
	if head == nil || head.Next == nil {
		return head
	}

	var less, equal, greater ListNode // dummy heads
	lessTail, equalTail, greaterTail := &less, &equal, &greater
	for cur := head; cur != nil; cur = cur.Next {
		switch {
		case cur.Val < head.Val:
			lessTail.Next = cur
			lessTail = cur
		case cur.Val > head.Val:
			greaterTail.Next = cur
			greaterTail = cur
		default:
			equalTail.Next = cur
			equalTail = cur
		}
	}
	lessTail.Next, greaterTail.Next = nil, nil

	// connect [less than pivot... ], [equal to pivot... ], [greater than pivot... ]
	equalTail.Next = sortListQuickSort(greater.Next)
	sortedLess := sortListQuickSort(less.Next)
	if sortedLess == nil {
		return equal.Next
	}
	tail := sortedLess
	for tail.Next != nil {
		tail = tail.Next
	}
	tail.Next = equal.Next
	return sortedLess
}

// sortListSwapValues: quick sort that leaves every node where it is and swaps
// values instead. A range is the nodes from head up to end, end excluded, and
// its first value is the pivot. Equal values all land on one side, so a run
// of them costs O(n²) here, as does a sorted list.
// Time: O(n log n) on average, O(n²) on a sorted list or a run of equal values
// Space: O(log n) for the recursion on average, O(n) worst case
func sortListSwapValues(head *ListNode) *ListNode {
	var quickSort func(head, end *ListNode)
	quickSort = func(head, end *ListNode) {
		if head == end || head.Next == end {
			return // zero nodes or one
		}
		pivot := partitionValues(head, end)
		quickSort(head, pivot)
		quickSort(pivot.Next, end)
	}

	quickSort(head, nil)
	return head
}

// partitionValues partitions the values of the nodes from head up to end,
// end excluded, around head's value, and returns the node where that value
// lands: smaller values before it, the rest after it.
func partitionValues(head, end *ListNode) *ListNode {
	pivot := head.Val
	last := head // the last node holding a value smaller than pivot, or head
	for cur := head.Next; cur != end; cur = cur.Next {
		if cur.Val < pivot {
			last = last.Next
			last.Val, cur.Val = cur.Val, last.Val
		}
	}
	head.Val, last.Val = last.Val, head.Val
	return last
}
