package dp

import "fmt"

func ExampleRobTree() {
	leaf := func(v int) *TreeNode { return &TreeNode{Val: v} }
	// [3,2,3,null,3,null,1]
	a := &TreeNode{3, &TreeNode{2, nil, leaf(3)}, &TreeNode{3, nil, leaf(1)}}
	// [3,4,5,1,3,null,1]
	b := &TreeNode{3, &TreeNode{4, leaf(1), leaf(3)}, &TreeNode{5, nil, leaf(1)}}
	fmt.Println(RobTree(a), RobTree(b), RobTree(nil))
	// Output: 7 9 0
}
