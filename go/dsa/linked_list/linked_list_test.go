package linkedlist

import (
	"fmt"
	. "gocode/dsa/types"
	"gocode/dsa/utils"
	"math/big"
	"math/rand/v2"
	"slices"

	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_reverseList(t *testing.T) {
	testCases := []struct {
		name     string
		input    []int
		expected []int
	}{
		{"multiple_nodes", []int{1, 2, 3, 4, 5}, []int{5, 4, 3, 2, 1}},
		{"single_node", []int{1}, []int{1}},
		{"two_nodes", []int{1, 2}, []int{2, 1}},
		{"nil", []int{}, []int{}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			want := utils.CreateLinkedList(tc.expected)
			impls := []struct {
				name string
				fn   func(*ListNode) *ListNode
			}{
				{"iterative", reverseList},
				{"recursive", reverseListRecursive},
			}
			for _, impl := range impls {
				head := utils.CreateLinkedList(tc.input)
				result := impl.fn(head)
				assert.True(t, utils.VerifyLinkedLists(want, result), "%s failed", impl.name)
			}
		})
	}
}

func Test_mergeTwoLists(t *testing.T) {
	testCases := []struct {
		name     string
		l1, l2   []int
		expected []int
	}{
		{"interleaved", []int{1, 3, 5, 7}, []int{2, 4, 6, 8}, []int{1, 2, 3, 4, 5, 6, 7, 8}},
		{"l1_nil", []int{}, []int{1, 2, 3}, []int{1, 2, 3}},
		{"l2_nil", []int{1, 2, 3}, []int{}, []int{1, 2, 3}},
		{"both_nil", []int{}, []int{}, []int{}},
		{"l1_shorter", []int{1, 2}, []int{3, 4, 5, 6}, []int{1, 2, 3, 4, 5, 6}},
		{"duplicates", []int{1, 1, 2}, []int{1, 2, 3}, []int{1, 1, 1, 2, 2, 3}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			got := mergeTwoLists(utils.CreateLinkedList(tc.l1), utils.CreateLinkedList(tc.l2))
			assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), got))
		})
	}
}

func Test_swapPairs(t *testing.T) {
	testCases := []struct {
		name     string
		input    []int
		expected []int
	}{
		{"even_length", []int{1, 2, 3, 4}, []int{2, 1, 4, 3}},
		{"odd_length", []int{1, 2, 3}, []int{2, 1, 3}},
		{"single_node", []int{1}, []int{1}},
		{"nil", []int{}, []int{}},
		{"two_nodes", []int{1, 2}, []int{2, 1}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			got := swapPairs(utils.CreateLinkedList(tc.input))
			assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), got))
		})
	}
}

func Test_hasCycle(t *testing.T) {
	tests := []struct {
		name     string
		build    func() *ListNode
		expected bool
	}{
		{
			name: "no_cycle",
			build: func() *ListNode {
				n1 := &ListNode{Val: 1}
				n2 := &ListNode{Val: 2}
				n3 := &ListNode{Val: 3}
				n1.Next = n2
				n2.Next = n3
				return n1
			},
			expected: false,
		},
		{
			name: "simple_cycle",
			build: func() *ListNode {
				n1 := &ListNode{Val: 1}
				n2 := &ListNode{Val: 2}
				n1.Next = n2
				n2.Next = n1 // cycle back to n1
				return n1
			},
			expected: true,
		},
		{
			name: "longer_cycle",
			build: func() *ListNode {
				n1 := &ListNode{Val: 1}
				n2 := &ListNode{Val: 2}
				n3 := &ListNode{Val: 3}
				n4 := &ListNode{Val: 4}
				n1.Next = n2
				n2.Next = n3
				n3.Next = n4
				n4.Next = n2 // cycle back to n2
				return n1
			},
			expected: true,
		},
		{
			name: "single_node_no_cycle",
			build: func() *ListNode {
				return &ListNode{Val: 1}
			},
			expected: false,
		},
		{
			name: "single_node_cycle",
			build: func() *ListNode {
				n1 := &ListNode{Val: 1}
				n1.Next = n1 // self-cycle
				return n1
			},
			expected: true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			head := tt.build()
			result := hasCycle(head)

			assert.Equal(t, tt.expected, result)
		})
	}
}

func Test_middleNode(t *testing.T) {
	tests := []struct {
		name     string
		build    func() *ListNode
		expected []int
	}{
		{
			name: "odd_length",
			build: func() *ListNode {
				n1 := &ListNode{Val: 1}
				n2 := &ListNode{Val: 2}
				n3 := &ListNode{Val: 3}
				n4 := &ListNode{Val: 4}
				n5 := &ListNode{Val: 5}
				n1.Next, n2.Next, n3.Next, n4.Next = n2, n3, n4, n5
				return n1
			},
			expected: []int{3, 4, 5}, // middle is 3
		},
		{
			name: "even_length",
			build: func() *ListNode {
				n1 := &ListNode{Val: 1}
				n2 := &ListNode{Val: 2}
				n3 := &ListNode{Val: 3}
				n4 := &ListNode{Val: 4}
				n5 := &ListNode{Val: 5}
				n6 := &ListNode{Val: 6}
				n1.Next, n2.Next, n3.Next, n4.Next, n5.Next = n2, n3, n4, n5, n6
				return n1
			},
			expected: []int{4, 5, 6}, // middle is 4 (second middle)
		},
		{
			name: "single_node",
			build: func() *ListNode {
				return &ListNode{Val: 1}
			},
			expected: []int{1},
		},
		{
			name: "two_nodes",
			build: func() *ListNode {
				n1 := &ListNode{Val: 1}
				n2 := &ListNode{Val: 2}
				n1.Next = n2
				return n1
			},
			expected: []int{2}, // second node is the middle
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			head := tt.build()
			mid := middleNode(head)

			// Collect values from mid to end
			vals := []int{}
			for cur := mid; cur != nil; cur = cur.Next {
				vals = append(vals, cur.Val)
			}

			assert.Equal(t, tt.expected, vals)
		})
	}
}

func Test_copyRandomList(t *testing.T) {
	tests := []struct {
		name  string
		build func() *Node
	}{
		{
			name:  "nil_input",
			build: func() *Node { return nil },
		},
		{
			name: "single_node",
			build: func() *Node {
				return &Node{Val: 1}
			},
		},
		{
			name: "two_nodes_no_random",
			build: func() *Node {
				n1 := &Node{Val: 1}
				n2 := &Node{Val: 2}
				n1.Next = n2
				return n1
			},
		},
		{
			name: "random_points_forward",
			build: func() *Node {
				n1 := &Node{Val: 1}
				n2 := &Node{Val: 2}
				n1.Next = n2
				n1.Random = n2
				return n1
			},
		},
		{
			name: "random_points_backward",
			build: func() *Node {
				n1 := &Node{Val: 1}
				n2 := &Node{Val: 2}
				n3 := &Node{Val: 3}
				n1.Next, n2.Next = n2, n3
				n3.Random = n1
				return n1
			},
		},
		{
			name: "random_self_loop",
			build: func() *Node {
				n1 := &Node{Val: 1}
				n1.Random = n1
				return n1
			},
		},
		{
			name: "full_random_structure",
			build: func() *Node {
				n1 := &Node{Val: 7}
				n2 := &Node{Val: 13}
				n3 := &Node{Val: 11}
				n4 := &Node{Val: 10}
				n5 := &Node{Val: 1}
				n1.Next, n2.Next, n3.Next, n4.Next = n2, n3, n4, n5
				n2.Random = n1
				n3.Random = n5
				n4.Random = n3
				n5.Random = n1
				return n1
			},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			for name, copyList := range map[string]func(*Node) *Node{"weaving": copyRandomList, "hash_map": copyRandomListHashMap} {
				head := tt.build()
				before := randomListShape(head)
				got := copyList(head)
				assert.True(t, verifyCopyRandomList(head, got), name)
				assert.Equal(t, before, randomListShape(head), "%s changed its input", name)
			}
		})
	}
}

// verifyCopyRandomList checks that got is a deep copy of head: the same
// values, Random pointers aimed at the same positions, and no node shared.
func verifyCopyRandomList(head, got *Node) bool {
	originals, originalAt := indexRandomList(head)
	copies, copyAt := indexRandomList(got)
	if len(originals) != len(copies) {
		return false
	}
	for i, c := range copies {
		if _, shared := originalAt[c]; shared {
			return false
		}
		o := originals[i]
		j, inCopy := copyAt[c.Random] // a Random into the original list is not in copyAt
		if c.Val != o.Val || !inCopy || j != originalAt[o.Random] {
			return false
		}
	}
	return true
}

// indexRandomList lists a 138 list's nodes and maps each to its position,
// and nil to -1.
func indexRandomList(head *Node) ([]*Node, map[*Node]int) {
	var nodes []*Node
	at := map[*Node]int{nil: -1}
	for cur := head; cur != nil; cur = cur.Next {
		at[cur] = len(nodes)
		nodes = append(nodes, cur)
	}
	return nodes, at
}

// randomListShape is each node's value and its Random's position, to check
// that a copy left the original as it was.
func randomListShape(head *Node) [][2]int {
	nodes, at := indexRandomList(head)
	shape := make([][2]int, len(nodes))
	for i, node := range nodes {
		shape[i] = [2]int{node.Val, at[node.Random]}
	}
	return shape
}

func Test_removeNthFromEnd(t *testing.T) {
	testCases := []struct {
		name     string
		input    []int
		n        int
		expected []int
	}{
		{"remove_last", []int{1, 2, 3, 4, 5}, 1, []int{1, 2, 3, 4}},
		{"remove_first", []int{1, 2, 3, 4, 5}, 5, []int{2, 3, 4, 5}},
		{"remove_middle", []int{1, 2, 3, 4, 5}, 3, []int{1, 2, 4, 5}},
		{"single_node", []int{1}, 1, []int{}},
		{"two_nodes_remove_first", []int{1, 2}, 2, []int{2}},
		{"two_nodes_remove_last", []int{1, 2}, 1, []int{1}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			got := removeNthFromEnd(utils.CreateLinkedList(tc.input), tc.n)
			assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), got))
		})
	}
}

func Test_rotateRight(t *testing.T) {
	testCases := []struct {
		name     string
		input    []int
		k        int
		expected []int
	}{
		{"k=2", []int{1, 2, 3, 4, 5}, 2, []int{4, 5, 1, 2, 3}},
		{"k=0", []int{1, 2, 3}, 0, []int{1, 2, 3}},
		{"k=length", []int{1, 2, 3}, 3, []int{1, 2, 3}},
		{"k_gt_length", []int{1, 2, 3}, 5, []int{2, 3, 1}}, // 5 % 3 = 2, last 2 move to front
		{"single_node", []int{1}, 10, []int{1}},
		{"empty", []int{}, 3, []int{}},
		{"two_nodes", []int{1, 2}, 1, []int{2, 1}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			got := rotateRight(utils.CreateLinkedList(tc.input), tc.k)
			assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), got))
		})
	}
}

func Test_addTwoNumbers(t *testing.T) {
	testCases := []struct {
		name     string
		l1, l2   []int // digits in reverse order (LSB first)
		expected []int
	}{
		{"no_carry", []int{1, 2, 3}, []int{4, 5, 6}, []int{5, 7, 9}},
		{"with_carry", []int{9, 9, 9}, []int{1}, []int{0, 0, 0, 1}},
		{"carry_at_end", []int{5}, []int{5}, []int{0, 1}},
		{"different_lengths", []int{2, 4, 3}, []int{5, 6, 4}, []int{7, 0, 8}}, // 342 + 465 = 807
		{"zeros", []int{0}, []int{0}, []int{0}},
		{"l2_longer", []int{1}, []int{9, 9}, []int{0, 0, 1}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			got := addTwoNumbers(utils.CreateLinkedList(tc.l1), utils.CreateLinkedList(tc.l2))
			assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), got))
		})
	}
}

func Test_oddEvenList(t *testing.T) {
	testCases := []struct {
		name     string
		input    []int
		expected []int
	}{
		{"five_nodes", []int{1, 2, 3, 4, 5}, []int{1, 3, 5, 2, 4}},
		{"four_nodes", []int{2, 1, 3, 5}, []int{2, 3, 1, 5}},
		{"single_node", []int{1}, []int{1}},
		{"two_nodes", []int{1, 2}, []int{1, 2}},
		{"three_nodes", []int{1, 2, 3}, []int{1, 3, 2}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			got := oddEvenList(utils.CreateLinkedList(tc.input))
			assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), got))

			got = oddEvenListClaude(utils.CreateLinkedList(tc.input))
			assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), got))
		})
	}
}

func Test_reverseKGroup(t *testing.T) {
	testCases := []struct {
		name     string
		input    []int
		k        int
		expected []int
	}{
		{"k=2", []int{1, 2, 3, 4, 5}, 2, []int{2, 1, 4, 3, 5}},
		{"k=3", []int{1, 2, 3, 4, 5}, 3, []int{3, 2, 1, 4, 5}},
		{"k=1_no_change", []int{1, 2, 3}, 1, []int{1, 2, 3}},
		{"k=length", []int{1, 2, 3, 4}, 4, []int{4, 3, 2, 1}},
		{"single_node", []int{1}, 1, []int{1}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			got := reverseKGroup(utils.CreateLinkedList(tc.input), tc.k)
			assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), got))
		})
	}
}

// values reads a list into a slice, nil for an empty list.
func values(head *ListNode) []int {
	var vals []int
	for ; head != nil; head = head.Next {
		vals = append(vals, head.Val)
	}
	return vals
}

// randomValues is up to maxLen values from 0 to maxVal, nil when empty, as
// values returns for an empty list.
func randomValues(r *rand.Rand, maxLen, maxVal int) []int {
	n := r.IntN(maxLen + 1)
	if n == 0 {
		return nil
	}
	vals := make([]int, n)
	for i := range vals {
		vals[i] = r.IntN(maxVal + 1)
	}
	return vals
}

func Test_linkedList_matchesSlices(t *testing.T) {
	// each function against the same change made to a plain slice
	r := rand.New(rand.NewPCG(206, 0))
	for trial := 0; trial < 300; trial++ {
		vals := randomValues(r, 12, 9)
		n := len(vals)

		reversed := slices.Clone(vals)
		slices.Reverse(reversed)
		assert.Equal(t, reversed, values(reverseList(utils.CreateLinkedList(vals))), "206: %v", vals)
		assert.Equal(t, reversed, values(reverseListRecursive(utils.CreateLinkedList(vals))), "206 recursive: %v", vals)

		swapped := slices.Clone(vals)
		for i := 0; i+1 < n; i += 2 {
			swapped[i], swapped[i+1] = swapped[i+1], swapped[i]
		}
		assert.Equal(t, swapped, values(swapPairs(utils.CreateLinkedList(vals))), "24: %v", vals)

		k := 1 + r.IntN(30)
		var rotated []int
		if n > 0 {
			rotated = append(slices.Clone(vals[n-k%n:]), vals[:n-k%n]...)
		}
		assert.Equal(t, rotated, values(rotateRight(utils.CreateLinkedList(vals), k)), "61: %v k=%d", vals, k)

		var oddEven []int
		for i := 0; i < n; i += 2 {
			oddEven = append(oddEven, vals[i])
		}
		for i := 1; i < n; i += 2 {
			oddEven = append(oddEven, vals[i])
		}
		assert.Equal(t, oddEven, values(oddEvenList(utils.CreateLinkedList(vals))), "328: %v", vals)
		assert.Equal(t, oddEven, values(oddEvenListClaude(utils.CreateLinkedList(vals))), "328 claude: %v", vals)

		if n == 0 {
			continue // 25, 19 and 876 promise at least one node
		}

		k = 1 + r.IntN(n)
		grouped := slices.Clone(vals)
		for i := 0; i+k <= n; i += k {
			slices.Reverse(grouped[i : i+k])
		}
		assert.Equal(t, grouped, values(reverseKGroup(utils.CreateLinkedList(vals), k)), "25: %v k=%d", vals, k)

		fromEnd := 1 + r.IntN(n)
		removed := slices.Delete(slices.Clone(vals), n-fromEnd, n-fromEnd+1)
		if len(removed) == 0 {
			removed = nil
		}
		assert.Equal(t, removed, values(removeNthFromEnd(utils.CreateLinkedList(vals), fromEnd)), "19: %v n=%d", vals, fromEnd)

		assert.Equal(t, vals[n/2:], values(middleNode(utils.CreateLinkedList(vals))), "876: %v", vals)
	}
}

func Test_mergeTwoLists_matchesSorting(t *testing.T) {
	r := rand.New(rand.NewPCG(21, 0))
	for trial := 0; trial < 300; trial++ {
		a, b := randomValues(r, 8, 9), randomValues(r, 8, 9)
		slices.Sort(a)
		slices.Sort(b)
		want := slices.Sorted(slices.Values(append(slices.Clone(a), b...)))
		if len(want) == 0 {
			want = nil
		}
		assert.Equal(t, want, values(mergeTwoLists(utils.CreateLinkedList(a), utils.CreateLinkedList(b))), "%v %v", a, b)
	}
}

// digitsOf is a number's digits, lowest first, as 2 stores them.
func digitsOf(number *big.Int) []int {
	text := number.String()
	digits := make([]int, len(text))
	for i := range text {
		digits[len(text)-1-i] = int(text[i] - '0')
	}
	return digits
}

func Test_addTwoNumbers_matchesBigInt(t *testing.T) {
	r := rand.New(rand.NewPCG(2, 0))
	for trial := 0; trial < 300; trial++ {
		a, b := new(big.Int), new(big.Int)
		a.SetString(fmt.Sprint(r.Uint64()>>r.IntN(64)), 10)
		b.SetString(fmt.Sprint(r.Uint64()>>r.IntN(64)), 10)
		want := digitsOf(new(big.Int).Add(a, b))
		got := values(addTwoNumbers(utils.CreateLinkedList(digitsOf(a)), utils.CreateLinkedList(digitsOf(b))))
		assert.Equal(t, want, got, "%v + %v", a, b)
	}
	// LeetCode's longest numbers, 100 digits: 10¹⁰⁰ - 1 plus 1
	nines := []int{}
	for range 100 {
		nines = append(nines, 9)
	}
	want := append(make([]int, 100), 1)
	assert.Equal(t, want, values(addTwoNumbers(utils.CreateLinkedList(nines), utils.CreateLinkedList([]int{1}))))
}

func Test_hasCycle_random(t *testing.T) {
	// the tail links back to node pos, or to nothing when pos is -1
	r := rand.New(rand.NewPCG(141, 0))
	for trial := 0; trial < 300; trial++ {
		n := r.IntN(12)
		nodes := make([]*ListNode, n)
		for i := range nodes {
			nodes[i] = &ListNode{Val: i}
			if i > 0 {
				nodes[i-1].Next = nodes[i]
			}
		}
		pos := -1
		if n > 0 && r.IntN(2) == 0 {
			pos = r.IntN(n)
			nodes[n-1].Next = nodes[pos]
		}
		var head *ListNode
		if n > 0 {
			head = nodes[0]
		}
		assert.Equal(t, pos != -1, hasCycle(head), "n=%d pos=%d", n, pos)
	}
}

func Test_copyRandomList_random(t *testing.T) {
	r := rand.New(rand.NewPCG(138, 0))
	for trial := 0; trial < 300; trial++ {
		build := func(seed uint64) *Node {
			pick := rand.New(rand.NewPCG(seed, 0))
			nodes := make([]*Node, pick.IntN(12))
			for i := range nodes {
				nodes[i] = &Node{Val: pick.IntN(5)}
				if i > 0 {
					nodes[i-1].Next = nodes[i]
				}
			}
			for _, node := range nodes {
				if j := pick.IntN(len(nodes) + 1); j < len(nodes) {
					node.Random = nodes[j]
				}
			}
			if len(nodes) == 0 {
				return nil
			}
			return nodes[0]
		}
		seed := r.Uint64()
		for name, copyList := range map[string]func(*Node) *Node{"weaving": copyRandomList, "hash_map": copyRandomListHashMap} {
			head := build(seed)
			before := randomListShape(head)
			got := copyList(head)
			assert.True(t, verifyCopyRandomList(head, got), "%s: %v", name, before)
			assert.Equal(t, before, randomListShape(head), "%s changed its input", name)
		}
	}
}

func Test_linkedList_largestInputs(t *testing.T) {
	// 206: LeetCode's 5000 nodes, 5000 frames deep for the recursive version
	vals := make([]int, 5000)
	for i := range vals {
		vals[i] = i
	}
	reversed := slices.Clone(vals)
	slices.Reverse(reversed)
	assert.Equal(t, reversed, values(reverseList(utils.CreateLinkedList(vals))))
	assert.Equal(t, reversed, values(reverseListRecursive(utils.CreateLinkedList(vals))))

	// 138: LeetCode's 1000 nodes, each Random aimed at its mirror
	nodes := make([]*Node, 1000)
	for i := range nodes {
		nodes[i] = &Node{Val: i}
		if i > 0 {
			nodes[i-1].Next = nodes[i]
		}
	}
	for i, node := range nodes {
		node.Random = nodes[len(nodes)-1-i]
	}
	assert.True(t, verifyCopyRandomList(nodes[0], copyRandomList(nodes[0])))
	assert.True(t, verifyCopyRandomList(nodes[0], copyRandomListHashMap(nodes[0])))
}
