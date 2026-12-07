package divideandconquer

import (
	"math/rand/v2"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

/**
 * 215. Kth Largest Element in an Array
 *
 * Both findKthLargest and findKthLargestAlt implement quickselect but express
 * the rank differently:
 *
 *   findKthLargest    — converts k to a 0-indexed target from the left:
 *                       target = len(nums)-k, then narrows the range until
 *                       the target falls in the pivot's block.
 *   findKthLargestAlt — works in terms of "rank from largest" (1-indexed):
 *                       the block [lt, gt] holds ranks n-gt through n-lt.
 *
 * Both share the same partition() helper (random pivot, three-way split).
 *
 * Test strategy:
 *   - LeetCode canonical examples.
 *   - k=1 (largest) and k=n (smallest) — the two boundary ranks.
 *   - Middle rank on sorted, reverse-sorted, and random input.
 *   - All-same values: every position holds the same answer.
 *   - Duplicates scattered through the array.
 *   - Single-element array: trivially returns that element.
 *   - LeetCode's largest input, 10⁵ values, sorted and all equal: the inputs
 *     that took seconds with a last-element pivot and a two-way split.
 *   - Random arrays checked against sorting, for every k.
 *   - partition() on its own: the three blocks, and nothing outside the range moves.
 */

var kthLargestFuncs = map[string]func([]int, int) int{
	"target_index":  findKthLargest,
	"rank_from_top": findKthLargestAlt,
}

func Test_findKthLargest(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		k        int
		expected int
	}{
		// -----------------------------------------------------------------------
		// LeetCode canonical examples
		// -----------------------------------------------------------------------
		{
			name:     "leetcode_example1",
			nums:     []int{3, 2, 1, 5, 6, 4},
			k:        2,
			expected: 5,
		},
		{
			name:     "leetcode_example2",
			nums:     []int{3, 2, 3, 1, 2, 4, 5, 5, 6},
			k:        4,
			expected: 4,
		},

		// -----------------------------------------------------------------------
		// Boundary ranks
		// -----------------------------------------------------------------------
		{
			// k=1 → the largest element.
			name:     "k1_largest",
			nums:     []int{3, 2, 1, 5, 6, 4},
			k:        1,
			expected: 6,
		},
		{
			// k=n → the smallest element.
			name:     "k_equals_n_smallest",
			nums:     []int{5, 3, 1, 2, 4},
			k:        5,
			expected: 1,
		},

		// -----------------------------------------------------------------------
		// Input orderings
		// -----------------------------------------------------------------------
		{
			name:     "already_sorted_ascending",
			nums:     []int{1, 2, 3, 4, 5},
			k:        2,
			expected: 4,
		},
		{
			name:     "reverse_sorted",
			nums:     []int{5, 4, 3, 2, 1},
			k:        3,
			expected: 3,
		},

		// -----------------------------------------------------------------------
		// Duplicates and uniform arrays
		// -----------------------------------------------------------------------
		{
			// All values the same — kth largest is always that value.
			name:     "all_same_values",
			nums:     []int{7, 7, 7},
			k:        2,
			expected: 7,
		},
		{
			// Scattered duplicates; ensures the partition handles equal elements.
			name:     "with_duplicates",
			nums:     []int{3, 1, 2, 3, 4, 3},
			k:        3,
			expected: 3,
		},
		{
			name:     "negative_numbers",
			nums:     []int{-10000, 10000, -1, 0},
			k:        3,
			expected: -1,
		},

		// -----------------------------------------------------------------------
		// Single element
		// -----------------------------------------------------------------------
		{
			name:     "single_element",
			nums:     []int{42},
			k:        1,
			expected: 42,
		},
	}

	for name, kthLargest := range kthLargestFuncs {
		for _, tt := range tests {
			t.Run(name+"/"+tt.name, func(t *testing.T) {
				assert.Equal(t, tt.expected, kthLargest(slices.Clone(tt.nums), tt.k))
			})
		}
	}
}

func Test_findKthLargest_largestInputs(t *testing.T) {
	// LeetCode's largest input: 10⁵ values in [-10⁴, 10⁴]
	const n = 100_000
	sorted := make([]int, n) // -10000 to 9999, five copies of each
	for i := range sorted {
		sorted[i] = i/5 - 10_000
	}
	equal := make([]int, n)
	for i := range equal {
		equal[i] = 7
	}

	for name, kthLargest := range kthLargestFuncs {
		t.Run(name, func(t *testing.T) {
			assert.Equal(t, -10_000, kthLargest(slices.Clone(sorted), n))
			assert.Equal(t, 9_999, kthLargest(slices.Clone(sorted), 1))
			assert.Equal(t, 0, kthLargest(slices.Clone(sorted), n/2))
			assert.Equal(t, 7, kthLargest(slices.Clone(equal), n/2))
		})
	}
}

func Test_findKthLargest_matchesSort(t *testing.T) {
	r := rand.New(rand.NewPCG(215, 0))
	for trial := 0; trial < 300; trial++ {
		nums := make([]int, 1+r.IntN(30))
		for i := range nums {
			nums[i] = r.IntN(11) - 5 // a small range, so values repeat
		}
		sorted := sortedCopy(nums)
		for k := 1; k <= len(nums); k++ {
			want := sorted[len(nums)-k]
			for name, kthLargest := range kthLargestFuncs {
				assert.Equal(t, want, kthLargest(slices.Clone(nums), k), "%s: %v k=%d", name, nums, k)
			}
		}
	}
}

// Test_partition checks the three-way partition on random ranges: below lt
// every value is less than the pivot, [lt, gt] holds only the pivot, above gt
// every value is greater, the range keeps its values, and nothing outside it moves.
func Test_partition(t *testing.T) {
	r := rand.New(rand.NewPCG(48, 0))
	for trial := 0; trial < 500; trial++ {
		input := make([]int, 1+r.IntN(20))
		for i := range input {
			input[i] = r.IntN(7)
		}
		left := r.IntN(len(input))
		right := left + r.IntN(len(input)-left)

		arr := slices.Clone(input)
		lt, gt := partition(arr, left, right)

		assert.True(t, left <= lt && lt <= gt && gt <= right, "bounds %d..%d in %d..%d", lt, gt, left, right)
		pivot := arr[lt]
		for i := left; i <= right; i++ {
			switch {
			case i < lt:
				assert.Less(t, arr[i], pivot, "left of the block at %d: %v", i, arr)
			case i > gt:
				assert.Greater(t, arr[i], pivot, "right of the block at %d: %v", i, arr)
			default:
				assert.Equal(t, pivot, arr[i], "inside the block at %d: %v", i, arr)
			}
		}
		assert.Equal(t, input[:left], arr[:left], "before the range")
		assert.Equal(t, input[right+1:], arr[right+1:], "after the range")
		assert.ElementsMatch(t, input[left:right+1], arr[left:right+1], "the range keeps its values")
	}
}
