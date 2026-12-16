// Package linkedlist holds the singly linked list templates: in-place
// reversal, fast/slow pointers (middle and cycle start), a fixed gap between
// two pointers, and merging behind a dummy head. Lines marked SLOT change
// from problem to problem.
package linkedlist

// ListNode is LeetCode's singly linked list node.
type ListNode struct {
	Val  int
	Next *ListNode
}

// Reverse reverses a list in place and returns the new head. Each step points
// cur back at prev, then moves both forward. 206; 92 and 25 reverse a segment
// between a dummy-anchored prev and the node after it; 234 and 143 reverse
// the second half.
func Reverse(head *ListNode) *ListNode {
	var prev *ListNode
	for cur := head; cur != nil; {
		next := cur.Next // save it before the link is overwritten
		cur.Next = prev
		prev, cur = cur, next
	}
	return prev
}

// Middle returns the middle node, the second of two for an even length. Fast
// moves two steps for each one slow takes, so slow is halfway when fast runs
// out. 876; 234 and 143 split here; 148 splits at the first middle (start
// fast at head.Next).
func Middle(head *ListNode) *ListNode {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	return slow
}

// DetectCycle returns the node where a cycle begins, or nil (Floyd). Once the
// pointers meet inside the cycle, a pointer from head and one from the meeting
// point reach the cycle start together: the head-to-start distance equals the
// meeting-to-start distance modulo the cycle length. 141, 142, 287.
func DetectCycle(head *ListNode) *ListNode {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
		if slow == fast {
			for p := head; p != slow; p, slow = p.Next, slow.Next {
			}
			return slow
		}
	}
	return nil
}

// RemoveNthFromEnd removes the nth node from the end in one pass. lead starts
// n+1 nodes ahead, so when lead falls off the end, trail sits just before the
// target. The dummy head makes removing the first node an ordinary case. 19,
// 61, 1721.
func RemoveNthFromEnd(head *ListNode, n int) *ListNode {
	dummy := &ListNode{Next: head}
	lead, trail := dummy, dummy
	for range n + 1 { // SLOT: the gap
		lead = lead.Next
	}
	for lead != nil {
		lead, trail = lead.Next, trail.Next
	}
	trail.Next = trail.Next.Next
	return dummy.Next
}

// MergeTwo merges two sorted lists by relinking their nodes. A dummy head and
// a tail pointer avoid special-casing the first node. 21; 23 merges k with a
// heap; 2, 328 and 86 build output lists behind dummies the same way.
func MergeTwo(a, b *ListNode) *ListNode {
	dummy := &ListNode{}
	tail := dummy
	for a != nil && b != nil {
		if a.Val <= b.Val { // SLOT: which node goes next
			tail.Next, a = a, a.Next
		} else {
			tail.Next, b = b, b.Next
		}
		tail = tail.Next
	}
	if a != nil {
		tail.Next = a
	} else {
		tail.Next = b
	}
	return dummy.Next
}
