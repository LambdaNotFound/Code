package bst

import "fmt"

func inorder(n *TreeNode) []int {
	if n == nil {
		return nil
	}
	return append(append(inorder(n.Left), n.Val), inorder(n.Right)...)
}

func ExampleIsValidBST() {
	valid := SortedArrayToBST([]int{1, 2, 3, 4, 5})
	// 5 is in the left subtree of 4, which only a bounds check catches.
	invalid := &TreeNode{Val: 4, Left: &TreeNode{Val: 2, Right: &TreeNode{Val: 5}}}
	fmt.Println(IsValidBST(valid), IsValidBST(invalid))
	// Output: true false
}

func ExampleSuccessor() {
	root := SortedArrayToBST([]int{10, 20, 30, 40, 50})
	fmt.Println(Successor(root, 20).Val, Successor(root, 25).Val, Successor(root, 50) == nil)
	// Output: 30 30 true
}

func ExampleInsert() {
	root := SortedArrayToBST([]int{2, 4, 6})
	root = Insert(root, 5)
	fmt.Println(inorder(root))
	// Output: [2 4 5 6]
}

func ExampleDelete() {
	root := SortedArrayToBST([]int{1, 2, 3, 4, 5, 6, 7})
	root = Delete(root, 4) // the root, with two children
	root = Delete(root, 1) // a leaf
	root = Delete(root, 9) // absent
	fmt.Println(root.Val, inorder(root), IsValidBST(root))
	// Output: 5 [2 3 5 6 7] true
}

func ExampleSortedArrayToBST() {
	root := SortedArrayToBST([]int{-10, -3, 0, 5, 9})
	fmt.Println(root.Val, inorder(root))
	// Output: 0 [-10 -3 0 5 9]
}
