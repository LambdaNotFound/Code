package linkedlist

import (
	. "gocode/dsa/types"
)

/**
 * 148. Sort List
 *
 * Top-down merge sort: cut the list at its middle with slow and fast
 * pointers, sort each half, and merge the halves by relinking their nodes.
 * divide_and_conquer/merge_sort.go has the same approach.
 *
 * Time: O(n log n)
 * Space: O(log n) for the recursion
 */
func sortList(head *ListNode) *ListNode {
	if head == nil || head.Next == nil {
		return head
	}

	merge := func(a, b *ListNode) *ListNode {
		dummy := &ListNode{}
		cur := dummy
		for a != nil && b != nil {
			if a.Val < b.Val {
				cur.Next = a
				a = a.Next
			} else {
				cur.Next = b
				b = b.Next
			}
			cur = cur.Next
		}
		if a != nil {
			cur.Next = a
		} else {
			cur.Next = b
		}
		return dummy.Next
	}

	// fast starts at head.Next so slow stops ONE node before midpoint
	slow, fast := head, head.Next
	for fast != nil && fast.Next != nil {
		slow = slow.Next
		fast = fast.Next.Next
	}

	// slow IS the node before mid — no pre pointer needed
	mid := slow.Next
	slow.Next = nil

	l1 := sortList(head)
	l2 := sortList(mid)
	return merge(l1, l2)
}

// sortListBottomUp: LeetCode's follow-up, O(1) space. Merge runs of width 1,
// 2, 4, … in passes over the list: each step cuts two runs off the front of
// what is left, merges them with 21's mergeTwoLists, and appends the result
// to the part already passed over. A pass whose run covers the whole list
// is the last.
// Time: O(n log n)
// Space: O(1)
func sortListBottomUp(head *ListNode) *ListNode {
	length := 0
	for cur := head; cur != nil; cur = cur.Next {
		length++
	}

	// cut detaches the first n nodes of list and returns the rest.
	cut := func(list *ListNode, n int) *ListNode {
		for ; list != nil && n > 1; n-- {
			list = list.Next
		}
		if list == nil {
			return nil
		}
		rest := list.Next
		list.Next = nil
		return rest
	}

	dummy := &ListNode{Next: head}
	for width := 1; width < length; width *= 2 {
		tail, rest := dummy, dummy.Next
		for rest != nil {
			left := rest
			right := cut(left, width)
			rest = cut(right, width)
			tail.Next = mergeTwoLists(left, right)
			for tail.Next != nil {
				tail = tail.Next
			}
		}
	}
	return dummy.Next
}
