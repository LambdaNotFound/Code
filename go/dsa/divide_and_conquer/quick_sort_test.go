package divideandconquer

import (
	"math/rand/v2"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

// The 148 list sorts in quick_sort.go are tested with merge sort's, in
// Test_sortListAllImpl and the tests after it in merge_sort_test.go.

func Test_quickSort(t *testing.T) {
	tests := []struct {
		name     string
		input    []int
		expected []int
	}{
		{name: "random_order", input: []int{5, 6, 7, 2, 1, 0}, expected: []int{0, 1, 2, 5, 6, 7}},
		{name: "already_sorted", input: []int{1, 2, 3, 4, 5}, expected: []int{1, 2, 3, 4, 5}},
		{name: "reverse_sorted", input: []int{5, 4, 3, 2, 1}, expected: []int{1, 2, 3, 4, 5}},
		{name: "empty", input: []int{}, expected: []int{}},
		{name: "single_element", input: []int{42}, expected: []int{42}},
		{name: "two_elements", input: []int{3, 1}, expected: []int{1, 3}},
		{name: "with_duplicates", input: []int{3, 1, 2, 1, 3}, expected: []int{1, 1, 2, 3, 3}},
		{name: "all_same", input: []int{7, 7, 7, 7}, expected: []int{7, 7, 7, 7}},
		{name: "negative_numbers", input: []int{-3, -1, -7, 2, 0}, expected: []int{-7, -3, -1, 0, 2}},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			arr := slices.Clone(tt.input)
			quickSort(arr, 0, len(arr)-1)
			assert.Equal(t, tt.expected, arr)
		})
	}
}

func Test_quickSort_matchesSort(t *testing.T) {
	r := rand.New(rand.NewPCG(16, 0))
	for trial := 0; trial < 300; trial++ {
		arr := make([]int, r.IntN(40))
		for i := range arr {
			arr[i] = r.IntN(11) - 5
		}
		want := sortedCopy(arr)
		quickSort(arr, 0, len(arr)-1)
		assert.Equal(t, want, arr)
	}
}

func Test_partitionLast(t *testing.T) {
	tests := []struct {
		name      string
		input     []int
		low, high int
		wantIdx   int
		wantArr   []int
	}{
		{
			name:  "basic",
			input: []int{7, 3, 4, 6, 5, 5}, low: 0, high: 5,
			wantIdx: 2, wantArr: []int{3, 4, 5, 6, 5, 7},
		},
		{
			name:  "pivot_already_smallest",
			input: []int{3, 7, 5, 9, 3}, low: 0, high: 4,
			// pivot = arr[4]=3; nothing < 3, swap arr[0] with arr[4]
			wantIdx: 0, wantArr: []int{3, 7, 5, 9, 3},
		},
		{
			name:  "two_elements_swap",
			input: []int{5, 2}, low: 0, high: 1,
			// pivot=2, 5>2 no swap, then arr[0]<->arr[1] → [2,5]
			wantIdx: 0, wantArr: []int{2, 5},
		},
		{
			name:  "subrange",
			input: []int{0, 5, 3, 1, 0}, low: 1, high: 4,
			// pivot=arr[4]=0; 5>0,3>0,1>0 → i stays at 1; swap arr[1]<->arr[4]
			wantIdx: 1, wantArr: []int{0, 0, 3, 1, 5},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			arr := slices.Clone(tt.input)
			got := partitionLast(arr, tt.low, tt.high)
			assert.Equal(t, tt.wantIdx, got)
			assert.Equal(t, tt.wantArr, arr)
		})
	}
}

func Test_partitionLastDesc(t *testing.T) {
	tests := []struct {
		name      string
		input     []int
		low, high int
		wantIdx   int
		wantArr   []int
	}{
		{
			name:  "basic",
			input: []int{7, 3, 4, 6, 5, 5}, low: 0, high: 5,
			wantIdx: 2, wantArr: []int{7, 6, 5, 3, 5, 4},
		},
		{
			name:  "two_elements_no_swap",
			input: []int{2, 5}, low: 0, high: 1,
			// pivot=arr[1]=5; arr[0]=2 < 5, not > pivot, i stays 0; swap arr[0]<->arr[1]
			wantIdx: 0, wantArr: []int{5, 2},
		},
		{
			name:  "pivot_already_largest",
			input: []int{3, 1, 2, 9}, low: 0, high: 3,
			// pivot=arr[3]=9; 3<9,1<9,2<9 none > pivot; i stays 0; swap arr[0]<->arr[3]
			wantIdx: 0, wantArr: []int{9, 1, 2, 3},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			arr := slices.Clone(tt.input)
			got := partitionLastDesc(arr, tt.low, tt.high)
			assert.Equal(t, tt.wantIdx, got)
			assert.Equal(t, tt.wantArr, arr)
		})
	}
}

func Test_partitionFirst(t *testing.T) {
	tests := []struct {
		name      string
		input     []int
		low, high int
		wantIdx   int
		wantArr   []int
	}{
		{
			name:  "basic",
			input: []int{7, 3, 4, 6, 5, 5}, low: 0, high: 5,
			wantIdx: 5, wantArr: []int{5, 3, 4, 6, 5, 7},
		},
		{
			name:  "pivot_smallest",
			input: []int{1, 4, 3, 2}, low: 0, high: 3,
			// pivot=arr[0]=1; j from 1..3: 4>1 no,3>1 no,2>1 no; i stays 1; swap arr[0]<->arr[0]
			wantIdx: 0, wantArr: []int{1, 4, 3, 2},
		},
		{
			name:  "two_elements",
			input: []int{3, 1}, low: 0, high: 1,
			// pivot=arr[0]=3; j=1: arr[1]=1<=3 swap arr[1]<->arr[1], i=2; swap arr[0]<->arr[1]
			wantIdx: 1, wantArr: []int{1, 3},
		},
		{
			name:  "all_smaller",
			input: []int{5, 1, 2, 3, 4}, low: 0, high: 4,
			// pivot=5; all <=5; i ends at 5 (out of range), swap arr[0]<->arr[4]
			wantIdx: 4, wantArr: []int{4, 1, 2, 3, 5},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			arr := slices.Clone(tt.input)
			got := partitionFirst(arr, tt.low, tt.high)
			assert.Equal(t, tt.wantIdx, got)
			assert.Equal(t, tt.wantArr, arr)
		})
	}
}

func Test_partitionFirstDesc(t *testing.T) {
	tests := []struct {
		name      string
		input     []int
		low, high int
		wantIdx   int
		wantArr   []int
	}{
		{
			name:  "basic",
			input: []int{7, 3, 4, 6, 5, 5}, low: 0, high: 5,
			wantIdx: 0, wantArr: []int{7, 3, 4, 6, 5, 5},
		},
		{
			name:  "pivot_smallest",
			input: []int{1, 4, 3, 2}, low: 0, high: 3,
			// pivot=arr[0]=1; i starts at 1; j=1: arr[1]=4>1 swap arr[1]<->arr[1] i=2;
			// j=2: arr[2]=3>1 swap arr[2]<->arr[2] i=3; j=3: arr[3]=2>1 swap arr[3]<->arr[3] i=4;
			// swap arr[0]<->arr[3]: {2,4,3,1}; return 3
			wantIdx: 3, wantArr: []int{2, 4, 3, 1},
		},
		{
			name:  "two_elements_descending",
			input: []int{1, 3}, low: 0, high: 1,
			// pivot=1; j=1: 3>1 swap arr[1]<->arr[1],i=2; swap arr[0]<->arr[1]
			wantIdx: 1, wantArr: []int{3, 1},
		},
		{
			name:  "already_descending_pivot_largest",
			input: []int{5, 4, 3, 2, 1}, low: 0, high: 4,
			// pivot=5; all < 5; none > pivot; i stays 1; swap arr[0]<->arr[0]
			wantIdx: 0, wantArr: []int{5, 4, 3, 2, 1},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			arr := slices.Clone(tt.input)
			got := partitionFirstDesc(arr, tt.low, tt.high)
			assert.Equal(t, tt.wantIdx, got)
			assert.Equal(t, tt.wantArr, arr)
		})
	}
}

// Every partition, on random ranges: the pivot lands at the returned index,
// with the right values on each side and nothing outside the range moved.
func Test_partitions_onRandomRanges(t *testing.T) {
	partitions := []struct {
		name       string
		partition  func([]int, int, int) int
		pivotIndex func(low, high int) int
		before     func(v, pivot int) bool // holds for every value before the pivot
	}{
		{"last", partitionLast, func(_, high int) int { return high }, func(v, p int) bool { return v < p }},
		{"last_desc", partitionLastDesc, func(_, high int) int { return high }, func(v, p int) bool { return v > p }},
		{"first", partitionFirst, func(low, _ int) int { return low }, func(v, p int) bool { return v <= p }},
		{"first_desc", partitionFirstDesc, func(low, _ int) int { return low }, func(v, p int) bool { return v > p }},
	}
	r := rand.New(rand.NewPCG(24, 0))
	for trial := 0; trial < 300; trial++ {
		input := make([]int, 1+r.IntN(20))
		for i := range input {
			input[i] = r.IntN(7)
		}
		low := r.IntN(len(input))
		high := low + r.IntN(len(input)-low)
		for _, p := range partitions {
			arr := slices.Clone(input)
			pivot := input[p.pivotIndex(low, high)]
			got := p.partition(arr, low, high)
			assert.Equal(t, pivot, arr[got], "%s: pivot at the returned index", p.name)
			for i := low; i <= high; i++ {
				if i != got {
					assert.Equal(t, i < got, p.before(arr[i], pivot), "%s: %v around index %d", p.name, arr, got)
				}
			}
			assert.Equal(t, input[:low], arr[:low], "%s: before the range", p.name)
			assert.Equal(t, input[high+1:], arr[high+1:], "%s: after the range", p.name)
		}
	}
}
