package linkedlist

import (
	. "gocode/dsa/types"
	"gocode/dsa/utils"
	"math/rand/v2"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_reorderList(t *testing.T) {
	testCases := []struct {
		name     string
		input    []int
		expected []int
	}{
		{"odd_length", []int{1, 2, 3, 4, 5}, []int{1, 5, 2, 4, 3}},
		{"even_length", []int{1, 2, 3, 4}, []int{1, 4, 2, 3}},
		{"two_nodes", []int{1, 2}, []int{1, 2}},
		{"single_node", []int{1}, []int{1}},
		{"three_nodes", []int{1, 2, 3}, []int{1, 3, 2}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			head := utils.CreateLinkedList(tc.input)
			reorderList(head) // in-place
			assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), head))
		})
	}
}

func Test_isPalindrome(t *testing.T) {
	testCases := []struct {
		name     string
		build    func() *ListNode
		expected bool
	}{
		{
			name: "palindrome_odd",
			build: func() *ListNode {
				return utils.CreateLinkedList([]int{1, 2, 1})
			},
			expected: true,
		},
		{
			name: "palindrome_even",
			build: func() *ListNode {
				return utils.CreateLinkedList([]int{1, 2, 2, 1})
			},
			expected: true,
		},
		{
			name: "not_palindrome",
			build: func() *ListNode {
				return utils.CreateLinkedList([]int{1, 2, 3})
			},
			expected: false,
		},
		{
			name: "single_node",
			build: func() *ListNode {
				return &ListNode{Val: 5}
			},
			expected: true,
		},
		{
			name: "two_nodes_palindrome",
			build: func() *ListNode {
				return utils.CreateLinkedList([]int{1, 1})
			},
			expected: true,
		},
		{
			name: "two_nodes_not_palindrome",
			build: func() *ListNode {
				return utils.CreateLinkedList([]int{1, 2})
			},
			expected: false,
		},
		{
			name: "longer_palindrome",
			build: func() *ListNode {
				return utils.CreateLinkedList([]int{1, 2, 3, 2, 1})
			},
			expected: true,
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			head := tc.build()
			before := values(head)
			assert.Equal(t, tc.expected, isPalindrome(head))
			assert.Equal(t, before, values(head), "the list must come back whole")
		})
	}
}

func Test_fastSlowPtr_matchesSlices(t *testing.T) {
	r := rand.New(rand.NewPCG(143, 0))
	for trial := 0; trial < 300; trial++ {
		vals := randomValues(r, 12, 1) // 0s and 1s, so palindromes are common
		if len(vals) == 0 {
			continue // both problems promise at least one node
		}

		var reordered []int
		for i, j := 0, len(vals)-1; i <= j; i, j = i+1, j-1 {
			reordered = append(reordered, vals[i])
			if i != j {
				reordered = append(reordered, vals[j])
			}
		}
		head := utils.CreateLinkedList(vals)
		reorderList(head)
		assert.Equal(t, reordered, values(head), "143: %v", vals)

		reversed := slices.Clone(vals)
		slices.Reverse(reversed)
		head = utils.CreateLinkedList(vals)
		assert.Equal(t, slices.Equal(vals, reversed), isPalindrome(head), "234: %v", vals)
		assert.Equal(t, vals, values(head), "234 must restore %v", vals)
	}
}
