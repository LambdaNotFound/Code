package divideandconquer

import (
	"math/rand/v2"
	"slices"
	"testing"

	. "gocode/dsa/types"
	"gocode/dsa/utils"

	"github.com/stretchr/testify/assert"
)

// sortedCopy returns a sorted copy of values: empty, not nil, for an empty
// input, as slices.Sorted would give.
func sortedCopy(values []int) []int {
	sorted := slices.Clone(values)
	slices.Sort(sorted)
	return sorted
}

// listValues reads a linked list back into a slice; an empty list gives [].
func listValues(head *ListNode) []int {
	values := []int{}
	for ; head != nil; head = head.Next {
		values = append(values, head.Val)
	}
	return values
}

// 148. Sort List: merge sort here, both quick sorts in quick_sort.go.
var sortListFuncs = map[string]func(*ListNode) *ListNode{
	"merge_sort":       sortList,
	"quick_sort":       sortListQuickSort,
	"swap_values_sort": sortListSwapValues,
}

func Test_sortListAllImpl(t *testing.T) {
	testCases := []struct {
		name     string
		list     []int
		expected []int
	}{
		{name: "leetcode_example1", list: []int{4, 2, 1, 3}, expected: []int{1, 2, 3, 4}},
		{name: "leetcode_example2", list: []int{-1, 5, 3, 4, 0}, expected: []int{-1, 0, 3, 4, 5}},
		{name: "leetcode_example3_empty", list: []int{}, expected: []int{}},
		{name: "single_node", list: []int{7}, expected: []int{7}},
		{name: "two_nodes_swapped", list: []int{2, 1}, expected: []int{1, 2}},
		{name: "already_sorted", list: []int{1, 2, 3, 4, 5}, expected: []int{1, 2, 3, 4, 5}},
		{name: "reverse_sorted", list: []int{5, 4, 3, 2, 1}, expected: []int{1, 2, 3, 4, 5}},
		{name: "with_duplicates", list: []int{3, 1, 2, 1, 3}, expected: []int{1, 1, 2, 3, 3}},
		{name: "duplicates_of_the_pivot", list: []int{2, 4, 2, 1, 3}, expected: []int{1, 2, 2, 3, 4}},
		{name: "all_same", list: []int{4, 4, 4, 4}, expected: []int{4, 4, 4, 4}},
		{name: "mixed_negatives", list: []int{10, -3, 7, -1, 2}, expected: []int{-3, -1, 2, 7, 10}},
	}

	for name, sort := range sortListFuncs {
		for _, tc := range testCases {
			t.Run(name+"/"+tc.name, func(t *testing.T) {
				assert.Equal(t, tc.expected, listValues(sort(utils.CreateLinkedList(tc.list))))
			})
		}
	}
}

func Test_sortList_matchesSort(t *testing.T) {
	r := rand.New(rand.NewPCG(148, 0))
	for trial := 0; trial < 300; trial++ {
		values := make([]int, r.IntN(40))
		for i := range values {
			values[i] = r.IntN(11) - 5
		}
		want := sortedCopy(values)
		for name, sort := range sortListFuncs {
			got := listValues(sort(utils.CreateLinkedList(values)))
			assert.Equal(t, want, got, "%s: %v", name, values)
		}
	}
}

func Test_sortList_largestLists(t *testing.T) {
	// LeetCode's largest list: 5 × 10⁴ nodes with values in [-10⁵, 10⁵]
	const n = 50_000
	r := rand.New(rand.NewPCG(5, 0))
	random := make([]int, n)
	for i := range random {
		random[i] = r.IntN(200_001) - 100_000
	}
	ascending := make([]int, n)
	for i := range ascending {
		ascending[i] = i - n/2
	}
	descending := slices.Clone(ascending)
	slices.Reverse(descending)
	equal := make([]int, n)

	sortedRandom := sortedCopy(random)
	for name, sort := range sortListFuncs {
		assert.Equal(t, sortedRandom, listValues(sort(utils.CreateLinkedList(random))), "%s: random", name)
	}
	// a sorted list is the quick sorts' O(n²) case, and a run of equal values
	// is swap_values_sort's, so only the others take those at this size
	assert.Equal(t, ascending, listValues(sortList(utils.CreateLinkedList(ascending))), "merge_sort: ascending")
	assert.Equal(t, ascending, listValues(sortList(utils.CreateLinkedList(descending))), "merge_sort: descending")
	assert.Equal(t, equal, listValues(sortList(utils.CreateLinkedList(equal))), "merge_sort: equal")
	assert.Equal(t, equal, listValues(sortListQuickSort(utils.CreateLinkedList(equal))), "quick_sort: equal")
}

func Test_MergeSort(t *testing.T) {
	tests := []struct {
		name     string
		input    []int
		expected []int
	}{
		{
			name:     "Empty slice",
			input:    []int{},
			expected: []int{},
		},
		{
			name:     "Single element",
			input:    []int{42},
			expected: []int{42},
		},
		{
			name:     "Already sorted",
			input:    []int{1, 2, 3, 4, 5},
			expected: []int{1, 2, 3, 4, 5},
		},
		{
			name:     "Reverse order",
			input:    []int{5, 4, 3, 2, 1},
			expected: []int{1, 2, 3, 4, 5},
		},
		{
			name:     "With duplicates",
			input:    []int{4, 2, 4, 1, 3, 2},
			expected: []int{1, 2, 2, 3, 4, 4},
		},
		{
			name:     "All same elements",
			input:    []int{7, 7, 7, 7},
			expected: []int{7, 7, 7, 7},
		},
		{
			name:     "Contains negative numbers",
			input:    []int{-3, -1, -7, 2, 0},
			expected: []int{-7, -3, -1, 0, 2},
		},
		{
			name:     "Random order",
			input:    []int{10, 1, 5, 8, 3, 2, 9, 4, 7, 6},
			expected: []int{1, 2, 3, 4, 5, 6, 7, 8, 9, 10},
		},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			input := slices.Clone(tc.input)
			assert.Equal(t, tc.expected, MergeSort(input))
			assert.Equal(t, tc.input, input, "the input is left as it was")
		})
	}
}

func Test_MergeSort_matchesSort(t *testing.T) {
	r := rand.New(rand.NewPCG(10, 0))
	for trial := 0; trial < 300; trial++ {
		values := make([]int, r.IntN(40))
		for i := range values {
			values[i] = r.IntN(11) - 5
		}
		assert.Equal(t, sortedCopy(values), MergeSort(values), "%v", values)
	}
}

func Test_merge_isStable(t *testing.T) {
	// equal ints look alike in a slice, but list nodes have identity: on a
	// tie, the first list's node must come first
	a, b := &ListNode{Val: 2}, &ListNode{Val: 2}
	head := merge(a, b)
	assert.Same(t, a, head)
	assert.Same(t, b, head.Next)
}

func Test_sortedListToBST(t *testing.T) {
	t.Run("nil_returns_nil", func(t *testing.T) {
		assert.Nil(t, sortedListToBST(nil))
	})

	t.Run("single_node", func(t *testing.T) {
		head := &ListNode{Val: 5}
		root := sortedListToBST(head)
		assert.NotNil(t, root)
		assert.Equal(t, 5, root.Val)
		assert.Nil(t, root.Left)
		assert.Nil(t, root.Right)
	})

	t.Run("three_nodes_balanced", func(t *testing.T) {
		// 1 -> 2 -> 3  =>  root=2, left=1, right=3
		head := utils.CreateLinkedList([]int{1, 2, 3})
		root := sortedListToBST(head)
		assert.Equal(t, 2, root.Val)
		assert.Equal(t, 1, root.Left.Val)
		assert.Equal(t, 3, root.Right.Val)
	})

	t.Run("two_nodes", func(t *testing.T) {
		// upper-midpoint: [1,2] → root=2, left=1, right=nil
		head := utils.CreateLinkedList([]int{1, 2})
		root := sortedListToBST(head)
		assert.NotNil(t, root)
		assert.Equal(t, 2, root.Val)
		assert.Equal(t, 1, root.Left.Val)
		assert.Nil(t, root.Right)
	})

	t.Run("leetcode_example1", func(t *testing.T) {
		// [-10,-3,0,5,9] → [0,-3,9,-10,null,5]
		root := sortedListToBST(utils.CreateLinkedList([]int{-10, -3, 0, 5, 9}))
		assert.Equal(t, 0, root.Val)
		assert.Equal(t, -3, root.Left.Val)
		assert.Equal(t, -10, root.Left.Left.Val)
		assert.Equal(t, 9, root.Right.Val)
		assert.Equal(t, 5, root.Right.Left.Val)
	})
}

// inorder lists a tree's values in order.
func inorder(root *TreeNode) []int {
	if root == nil {
		return []int{}
	}
	return append(append(inorder(root.Left), root.Val), inorder(root.Right)...)
}

// balancedHeight returns the tree's height, or -1 if some node's subtrees
// differ in height by more than one.
func balancedHeight(root *TreeNode) int {
	if root == nil {
		return 0
	}
	left, right := balancedHeight(root.Left), balancedHeight(root.Right)
	if left < 0 || right < 0 || left-right > 1 || right-left > 1 {
		return -1
	}
	return 1 + max(left, right)
}

func Test_sortedListToBST_balancedForEveryLength(t *testing.T) {
	for n := 0; n <= 64; n++ {
		values := make([]int, n)
		for i := range values {
			values[i] = 2*i - n // sorted, with negatives
		}
		root := sortedListToBST(utils.CreateLinkedList(values))
		assert.Equal(t, values, inorder(root), "n=%d: inorder gives the list back", n)
		assert.GreaterOrEqual(t, balancedHeight(root), 0, "n=%d: height-balanced", n)
	}
}
