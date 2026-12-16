package binarytree

import (
	"fmt"
	"math"
	"slices"
)

const null = math.MinInt // a missing node in LeetCode's level-order text

// fromLevelOrder builds a tree from LeetCode's level-order list.
func fromLevelOrder(vals ...int) *TreeNode {
	if len(vals) == 0 || vals[0] == null {
		return nil
	}
	root := &TreeNode{Val: vals[0]}
	queue := []*TreeNode{root}
	for i := 1; i < len(vals); i += 2 {
		n := queue[0]
		queue = queue[1:]
		if vals[i] != null {
			n.Left = &TreeNode{Val: vals[i]}
			queue = append(queue, n.Left)
		}
		if i+1 < len(vals) && vals[i+1] != null {
			n.Right = &TreeNode{Val: vals[i+1]}
			queue = append(queue, n.Right)
		}
	}
	return root
}

func find(root *TreeNode, val int) *TreeNode {
	if root == nil || root.Val == val {
		return root
	}
	if n := find(root.Left, val); n != nil {
		return n
	}
	return find(root.Right, val)
}

func ExampleMaxPathSum() {
	fmt.Println(MaxPathSum(fromLevelOrder(-10, 9, 20, null, null, 15, 7)))
	fmt.Println(MaxPathSum(fromLevelOrder(-3)))
	// Output:
	// 42
	// -3
}

func ExamplePathSum() {
	root := fromLevelOrder(5, 4, 8, 11, null, 13, 4, 7, 2, null, null, 5, 1)
	fmt.Println(PathSum(root, 22))
	// Output: [[5 4 11 2] [5 8 4 5]]
}

func ExampleLevelOrder() {
	fmt.Println(LevelOrder(fromLevelOrder(3, 9, 20, null, null, 15, 7)))
	// Output: [[3] [9 20] [15 7]]
}

func ExampleInorder() {
	root := fromLevelOrder(5, 3, 6, 2, 4, null, null, 1)
	fmt.Println(slices.Collect(Inorder(root)))
	k := 3 // 230: the kth smallest, stopping the traversal there
	for v := range Inorder(root) {
		if k--; k == 0 {
			fmt.Println(v)
			break
		}
	}
	// Output:
	// [1 2 3 4 5 6]
	// 3
}

func ExampleLowestCommonAncestor() {
	root := fromLevelOrder(3, 5, 1, 6, 2, 0, 8, null, null, 7, 4)
	fmt.Println(LowestCommonAncestor(root, find(root, 5), find(root, 1)).Val)
	fmt.Println(LowestCommonAncestor(root, find(root, 5), find(root, 4)).Val)
	// Output:
	// 3
	// 5
}

func ExampleBuildTree() {
	fmt.Println(LevelOrder(BuildTree([]int{3, 9, 20, 15, 7}, []int{9, 3, 15, 20, 7})))
	// Output: [[3] [9 20] [15 7]]
}
