package bst

import . "gocode/dsa/types"

/**
 * 285. Inorder Successor in BST
 *
 * BST inorder traversal, sorted
 *
 *        p.val,  _
 *              greater
 */
func inorderSuccessor(root, p *TreeNode) *TreeNode {
	var res *TreeNode
	for root != nil {
		if p.Val < root.Val {
			res = root
			root = root.Left
		} else {
			root = root.Right
		}
	}

	return res
}
