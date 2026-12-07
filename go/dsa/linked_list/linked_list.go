package linkedlist

import (
	. "gocode/dsa/types"
)

/**
 * 21. Merge Two Sorted Lists
 *
 * Link the smaller head onto a dummy node's tail until one list runs out,
 * then attach the rest of the other. heap/merge_k_lists.go merges k lists.
 *
 * Time: O(m + n)
 * Space: O(1)
 */
func mergeTwoLists(list1 *ListNode, list2 *ListNode) *ListNode {
	dummy := ListNode{}
	cur := &dummy

	for list1 != nil && list2 != nil {
		if list1.Val < list2.Val {
			cur.Next = list1
			list1 = list1.Next
		} else {
			cur.Next = list2
			list2 = list2.Next
		}
		cur = cur.Next
	}

	if list1 != nil {
		cur.Next = list1
	} else if list2 != nil {
		cur.Next = list2
	}

	return dummy.Next
}

/**
 * 206. Reverse Linked List
 *
 * Walk the list once, pointing each node back at the one before it.
 *
 * Time: O(n)
 * Space: O(1)
 */
func reverseList(head *ListNode) *ListNode {
	var pre *ListNode
	for cur := head; cur != nil; {
		next := cur.Next
		cur.Next = pre
		pre = cur
		cur = next
	}
	return pre
}

// reverseListRecursive: reverse everything after head, whose first node,
// tail, becomes the reversed part's last; then hang head after tail.
// Time: O(n)
// Space: O(n) for the recursion, 5000 frames at LeetCode's limit
func reverseListRecursive(head *ListNode) *ListNode {
	if head == nil || head.Next == nil {
		return head
	}

	tail := head.Next
	newHead := reverseListRecursive(tail)
	head.Next = nil // reset pointer
	tail.Next = head

	return newHead
}

/**
 * 24. Swap Nodes in Pairs
 *
 * pre is the node before the pair, a dummy at first. Each swap relinks
 *
 *     pre -> newTail -> newHead -> rest
 * into
 *     pre -> newHead -> newTail -> rest
 *
 * and pre moves on to newTail, now the pair's second node.
 *
 * Time: O(n)
 * Space: O(1)
 */
func swapPairs(head *ListNode) *ListNode {
	dummy := ListNode{Next: head}

	pre, newTail := &dummy, head
	for newTail != nil && newTail.Next != nil {
		newHead := newTail.Next
		newTail.Next = newHead.Next
		newHead.Next = newTail

		pre.Next = newHead
		pre = newTail
		newTail = pre.Next
	}

	return dummy.Next
}

/**
 * 25. Reverse Nodes in k-Group
 *
 * Count the nodes, then reverse each of the count / k full groups in place:
 * the group's first node, curr, stays put while each node after it moves to
 * the group's front, right after prev. A last group shorter than k stays as
 * it is.
 *
 * Time: O(n)
 * Space: O(1)
 */
func reverseKGroup(head *ListNode, k int) *ListNode {
	var count int
	curr := head
	for curr != nil {
		count++
		curr = curr.Next
	}

	dummy := &ListNode{Next: head}
	prev := dummy

	for i := 0; i < count/k; i++ {
		curr = prev.Next
		for j := 1; j < k; j++ {
			nextNode := curr.Next
			curr.Next = nextNode.Next
			nextNode.Next = prev.Next
			prev.Next = nextNode
		}
		prev = curr
	}

	return dummy.Next
}

/**
 * 19. Remove Nth Node From End of List
 *
 * fast starts n nodes ahead, so when it runs off the end, slow is the nth
 * node from the end and pre the node before it, the dummy when slow is the
 * head.
 *
 * Time: O(L), one pass
 * Space: O(1)
 */
func removeNthFromEnd(head *ListNode, n int) *ListNode {
	fast, slow := head, head
	for i := 0; i < n; i++ {
		fast = fast.Next
	}

	dummy := &ListNode{}
	dummy.Next = head
	pre := dummy
	for fast != nil {
		fast = fast.Next
		pre = slow
		slow = slow.Next
	}
	pre.Next = slow.Next

	return dummy.Next
}

/**
 * 141. Linked List Cycle
 *
 * if there is a loop and the faster pointer is approaching the
 * slow pointer, there can only be 2 cases:
 *     1. the faster pointer is 1 step behind the slow pointer
 *     2. the faster pointer is 2 step behind the slow pointer
 *
 * in case 1, faster pointer will meet slow pointer in next step
 * in case 2, it will reduces to case 1 in next step
 *
 * Time: O(n)
 * Space: O(1)
 */
func hasCycle(head *ListNode) bool {
	fast, slow := head, head
	for fast != nil && fast.Next != nil {
		fast = fast.Next.Next
		slow = slow.Next
		if fast == slow {
			return true
		}
	}
	return false
}

/**
 * 876. Middle of the Linked List
 *
 * fast moves two nodes for each one slow moves, so slow is halfway when fast
 * reaches the end: the second middle on an even length, as LeetCode asks.
 *
 * Time: O(n)
 * Space: O(1)
 */
func middleNode(head *ListNode) *ListNode {
	fast, slow := head, head
	for fast != nil && fast.Next != nil {
		fast = fast.Next.Next
		slow = slow.Next
	}

	return slow
}

/**
 * 138. Copy List with Random Pointer
 *
 * 1. Hash map from each node to its copy: O(n) time and O(n) space;
 *    copyRandomListHashMap below.
 * 2. In-place weaving: put each copy right after its original, so an
 *    original's Random.Next is its random node's copy. Set the copies'
 *    Random pointers that way, then unweave the two lists, which leaves the
 *    input as it was.
 *
 * Time: O(n)
 * Space: O(1) beyond the copies
 */
func copyRandomList(head *Node) *Node {
	for cur := head; cur != nil; { // Weave copied nodes into the original list
		copy := &Node{Val: cur.Val}
		next := cur.Next

		copy.Next = next
		cur.Next = copy

		cur = next
	}

	for cur := head; cur != nil; { // Set random pointers for copies before unweaving
		copy := cur.Next
		if cur.Random != nil {
			copy.Random = cur.Random.Next
		}
		cur = copy.Next
	}

	dummy := &Node{}
	copyTail := dummy
	for cur := head; cur != nil; {
		copy := cur.Next
		nextOriginal := copy.Next

		copyTail.Next = copy // Unweave the lists: separate copy
		copyTail = copyTail.Next

		cur.Next = nextOriginal // Unweave the lists: separate original
		cur = nextOriginal
	}

	return dummy.Next
}

// copyRandomListHashMap: map each node to a new copy in one pass, then set
// each copy's Next and Random through the map in a second. nil maps to nil,
// so neither pointer needs a check.
// Time: O(n)
// Space: O(n) for the map
func copyRandomListHashMap(head *Node) *Node {
	copies := map[*Node]*Node{nil: nil}
	for cur := head; cur != nil; cur = cur.Next {
		copies[cur] = &Node{Val: cur.Val}
	}
	for cur := head; cur != nil; cur = cur.Next {
		copies[cur].Next = copies[cur.Next]
		copies[cur].Random = copies[cur.Random]
	}
	return copies[head]
}

/**
 * 61. Rotate List
 *
 * One pass finds the length and the tail. Rotating by k moves the last
 * k % length nodes to the front: cut before node length - k % length, and
 * hang the old head after the old tail.
 *
 * Time: O(n)
 * Space: O(1)
 */
func rotateRight(head *ListNode, k int) *ListNode {
	if head == nil {
		return head
	}

	// single pass: compute length AND capture tail
	length := 1
	tail := head
	for tail.Next != nil {
		tail = tail.Next
		length++
	}

	offset := length - k%length
	if offset == length {
		return head
	}

	// find split point
	cur := head
	for i := 0; i < offset-1; i++ {
		cur = cur.Next
	}

	// rewire
	newHead := cur.Next
	cur.Next = nil
	tail.Next = head
	return newHead
}

/**
 * 2. Add Two Numbers
 *
 * The lists hold the digits lowest first, so add them as on paper, from the
 * front, carrying into the next node; a carry left at the end adds a node.
 *
 * Time: O(max(m, n))
 * Space: O(1) beyond the answer
 */
func addTwoNumbers(l1 *ListNode, l2 *ListNode) *ListNode {
	dummy := &ListNode{}
	cur := dummy
	carry := 0

	val := func(node *ListNode) int {
		if node == nil {
			return 0
		}
		return node.Val
	}

	for l1 != nil || l2 != nil || carry != 0 {
		sum := val(l1) + val(l2) + carry
		carry = sum / 10
		cur.Next = &ListNode{Val: sum % 10}
		cur = cur.Next
		if l1 != nil {
			l1 = l1.Next
		}
		if l2 != nil {
			l2 = l2.Next
		}
	}

	return dummy.Next
}

/**
 * 328. Odd Even Linked List
 *
 * Unlink the nodes into an odd-position list and an even-position list, each
 * behind a dummy, then hang the even list after the odd list's last node.
 *
 * Time: O(n)
 * Space: O(1)
 */
func oddEvenList(head *ListNode) *ListNode {
	if head == nil || head.Next == nil {
		return head
	}

	dummyOdd, dummyEven := &ListNode{}, &ListNode{}
	preOdd, preEven := dummyOdd, dummyEven
	cur := head
	for cur != nil && cur.Next != nil {
		next := cur.Next
		cur.Next = next.Next
		next.Next = nil

		preOdd.Next = cur
		preOdd = preOdd.Next

		cur = cur.Next

		preEven.Next = next
		preEven = preEven.Next
	}

	if cur != nil {
		cur.Next = dummyEven.Next
	} else {
		preOdd.Next = dummyEven.Next
	}

	return dummyOdd.Next
}

// oddEvenListClaude: the same split without dummies. odd and even walk the
// list in step, each skipping over the other's next node.
// Time: O(n)
// Space: O(1)
func oddEvenListClaude(head *ListNode) *ListNode {
	if head == nil || head.Next == nil {
		return head
	}

	odd, even := head, head.Next
	evenHead := even // anchor even list's head

	for even != nil && even.Next != nil {
		odd.Next = even.Next
		odd = odd.Next
		even.Next = odd.Next
		even = even.Next
	}

	odd.Next = evenHead // splice even list onto odd list
	return head
}
