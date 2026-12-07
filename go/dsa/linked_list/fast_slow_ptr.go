package linkedlist

import (
	. "gocode/dsa/types"
)

/**
 * 143. Reorder List
 *
 * L0 → Ln → L1 → Ln-1 → …: cut the list at its middle, reverse the second
 * half, then interleave the halves.
 *
 * Time: O(n)
 * Space: O(1)
 */
func reorderList(head *ListNode) {
	if head == nil || head.Next == nil {
		return
	}

	// Step 1: Find middle via fast/slow pointers
	slow, fast := head, head
	for fast.Next != nil && fast.Next.Next != nil {
		slow = slow.Next
		fast = fast.Next.Next
	}
	// slow is now at the middle — cut the list here
	secondHalf := slow.Next
	slow.Next = nil

	// Step 2: Reverse second half
	var prev *ListNode
	for curr := secondHalf; curr != nil; {
		next := curr.Next
		curr.Next = prev
		prev = curr
		curr = next
	}
	// prev is now the head of the reversed second half

	// Step 3: Merge two halves — l1 from front, l2 from back
	l1, l2 := head, prev
	for l2 != nil {
		l1Next, l2Next := l1.Next, l2.Next
		l1.Next = l2
		l2.Next = l1Next
		l1, l2 = l1Next, l2Next
	}
}

/**
 * 234. Palindrome Linked List
 *
 * Reverse the second half in place with 206's reverseList and compare it
 * with the first half, then reverse it back, so the caller gets its list
 * back whole. The first half's last node keeps pointing at the middle node
 * throughout, which is what lets the second reversal reconnect the halves.
 *
 * Time: O(n)
 * Space: O(1)
 */
func isPalindrome(head *ListNode) bool {
	// Step 1: find middle via fast/slow pointers
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow = slow.Next
		fast = fast.Next.Next
	}

	// Step 2: reverse second half
	secondHalf := reverseList(slow)

	// Step 3: compare first and reversed second half
	palindrome := true
	for left, right := head, secondHalf; right != nil; left, right = left.Next, right.Next {
		if left.Val != right.Val {
			palindrome = false
			break
		}
	}

	// Step 4: restore the second half
	reverseList(secondHalf)
	return palindrome
}
