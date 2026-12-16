package linkedlist

import "fmt"

func fromSlice(vals ...int) *ListNode {
	dummy := &ListNode{}
	tail := dummy
	for _, v := range vals {
		tail.Next = &ListNode{Val: v}
		tail = tail.Next
	}
	return dummy.Next
}

func toSlice(head *ListNode) []int {
	var out []int
	for ; head != nil; head = head.Next {
		out = append(out, head.Val)
	}
	return out
}

func ExampleReverse() {
	fmt.Println(toSlice(Reverse(fromSlice(1, 2, 3, 4, 5))), toSlice(Reverse(nil)))
	// Output: [5 4 3 2 1] []
}

func ExampleMiddle() {
	fmt.Println(Middle(fromSlice(1, 2, 3, 4, 5)).Val, Middle(fromSlice(1, 2, 3, 4, 5, 6)).Val)
	// Output: 3 4
}

func ExampleDetectCycle() {
	head := fromSlice(3, 2, 0, -4)
	head.Next.Next.Next.Next = head.Next // the tail links back to 2
	fmt.Println(DetectCycle(head).Val, DetectCycle(fromSlice(1, 2)) == nil)
	// Output: 2 true
}

func ExampleRemoveNthFromEnd() {
	fmt.Println(toSlice(RemoveNthFromEnd(fromSlice(1, 2, 3, 4, 5), 2)), toSlice(RemoveNthFromEnd(fromSlice(1), 1)))
	// Output: [1 2 3 5] []
}

func ExampleMergeTwo() {
	fmt.Println(toSlice(MergeTwo(fromSlice(1, 2, 4), fromSlice(1, 3, 4))))
	// Output: [1 1 2 3 4 4]
}
