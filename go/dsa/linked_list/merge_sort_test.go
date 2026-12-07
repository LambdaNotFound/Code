package linkedlist

import (
	. "gocode/dsa/types"
	"gocode/dsa/utils"
	"math/rand/v2"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_sortList(t *testing.T) {
	testCases := []struct {
		name     string
		input    []int
		expected []int
	}{
		{"unsorted", []int{4, 2, 1, 3}, []int{1, 2, 3, 4}},
		{"reverse_sorted", []int{5, 4, 3, 2, 1}, []int{1, 2, 3, 4, 5}},
		{"already_sorted", []int{1, 2, 3, 4, 5}, []int{1, 2, 3, 4, 5}},
		{"duplicates", []int{3, 1, 2, 1, 3}, []int{1, 1, 2, 3, 3}},
		{"single_node", []int{1}, []int{1}},
		{"two_nodes_sorted", []int{1, 2}, []int{1, 2}},
		{"two_nodes_unsorted", []int{2, 1}, []int{1, 2}},
		{"all_same", []int{2, 2, 2}, []int{2, 2, 2}},
		{"empty", []int{}, []int{}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			for name, sort := range sortVersions {
				got := sort(utils.CreateLinkedList(tc.input))
				assert.True(t, utils.VerifyLinkedLists(utils.CreateLinkedList(tc.expected), got), name)
			}
		})
	}
}

var sortVersions = map[string]func(*ListNode) *ListNode{"top_down": sortList, "bottom_up": sortListBottomUp}

func Test_sortList_matchesSorting(t *testing.T) {
	r := rand.New(rand.NewPCG(148, 0))
	for trial := 0; trial < 300; trial++ {
		vals := randomValues(r, 20, 9)
		want := slices.Sorted(slices.Values(vals))
		if len(want) == 0 {
			want = nil
		}
		for name, sort := range sortVersions {
			assert.Equal(t, want, values(sort(utils.CreateLinkedList(vals))), "%s: %v", name, vals)
		}
	}
	// LeetCode's 5 × 10⁴ nodes, in falling order
	vals := make([]int, 50_000)
	for i := range vals {
		vals[i] = 100_000 - 4*i
	}
	want := slices.Sorted(slices.Values(vals))
	for name, sort := range sortVersions {
		assert.Equal(t, want, values(sort(utils.CreateLinkedList(vals))), name)
	}
}
