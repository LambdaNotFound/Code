package divideandconquer

import . "gocode/dsa/types"

/**
 * Merge sort on a slice
 *
 * Sort each half, then merge the two sorted halves. The merge takes from the
 * left half on ties, which keeps equal values in their input order: the sort
 * is stable. It returns a new slice and leaves arr as it was, except that a
 * slice of 0 or 1 elements comes back as is.
 *
 * Time: O(n log n)
 * Space: O(n) for the merged slices, plus O(log n) for the recursion
 */
func MergeSort(arr []int) []int {
	if len(arr) <= 1 {
		return arr
	}

	mid := len(arr) / 2

	// Divide
	left := MergeSort(arr[:mid])
	right := MergeSort(arr[mid:])

	// Conquer (merge two sorted halves)
	return mergeSlices(left, right)
}

// mergeSlices combines two sorted slices into a new one, taking from left on ties.
func mergeSlices(left, right []int) []int {
	result := make([]int, 0, len(left)+len(right))
	i, j := 0, 0

	for i < len(left) && j < len(right) {
		if left[i] <= right[j] {
			result = append(result, left[i])
			i++
		} else {
			result = append(result, right[j])
			j++
		}
	}

	// Append leftovers
	result = append(result, left[i:]...)
	result = append(result, right[j:]...)

	return result
}

/**
 * 148. Sort List
 *
 * Given the head of a linked list, return the list after sorting it in
 * ascending order.
 *
 * Top-down merge sort: cut the list at its middle with slow and fast
 * pointers, sort each half, and merge the halves by relinking their nodes.
 *
 * Time: O(n log n)
 * Space: O(log n) for the recursion. LeetCode's follow-up asks for O(1)
 * space, which takes a bottom-up merge sort.
 */
func sortList(head *ListNode) *ListNode {
	if head == nil || head.Next == nil {
		return head
	}

	slow, fast := head, head.Next
	for fast.Next != nil && fast.Next.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	mid := slow.Next // exact midpoint
	slow.Next = nil  // divide the list into two

	firstHalf, secondHalf := sortList(head), sortList(mid)
	return merge(firstHalf, secondHalf)
}

// merge relinks two sorted lists into one, taking from first on ties.
func merge(first *ListNode, second *ListNode) *ListNode {
	dummy := ListNode{}
	cur := &dummy

	for first != nil && second != nil {
		if first.Val <= second.Val {
			cur.Next = first
			first = first.Next
		} else {
			cur.Next = second
			second = second.Next
		}
		cur = cur.Next
	}

	if first != nil {
		cur.Next = first
	} else {
		cur.Next = second
	}
	return dummy.Next
}

/**
 * 109. Convert Sorted List to Binary Search Tree
 *
 * Given the head of a singly linked list whose elements are sorted in
 * ascending order, convert it to a height-balanced binary search tree.
 *
 * The middle node is the root; the nodes before it build the left subtree
 * and the nodes after it the right one. Slow and fast pointers find the
 * middle, and the list is cut there, so the input list does not survive.
 *
 * Time: O(n log n), since finding the middle walks half of every sublist on
 * each of the log n levels
 * Space: O(log n) for the recursion
 */
func sortedListToBST(head *ListNode) *TreeNode {
	if head == nil {
		return nil
	}
	if head.Next == nil {
		return &TreeNode{Val: head.Val}
	}

	slow, fast := head, head.Next
	for fast.Next != nil && fast.Next.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	mid := slow.Next // exact midpoint
	slow.Next = nil  // divide the list into two

	root := &TreeNode{Val: mid.Val}
	root.Left = sortedListToBST(head)
	root.Right = sortedListToBST(mid.Next)

	return root
}
