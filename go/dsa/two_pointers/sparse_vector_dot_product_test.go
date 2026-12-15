package twopointers

import (
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_dotProduct(t *testing.T) {
	tests := []struct {
		name     string
		nums1    []int
		nums2    []int
		expected int
	}{
		{name: "leetcode_example", nums1: []int{1, 0, 0, 2, 3}, nums2: []int{0, 3, 0, 4, 0}, expected: 8},
		{name: "all_zeros_v1", nums1: []int{0, 0, 0}, nums2: []int{1, 2, 3}, expected: 0},
		{name: "all_zeros_v2", nums1: []int{1, 2, 3}, nums2: []int{0, 0, 0}, expected: 0},
		{name: "no_index_overlap", nums1: []int{1, 0}, nums2: []int{0, 1}, expected: 0},
		{name: "single_element", nums1: []int{5}, nums2: []int{3}, expected: 15},
		{name: "both_dense", nums1: []int{1, 2, 3}, nums2: []int{4, 5, 6}, expected: 32},
		{name: "negatives", nums1: []int{-1, 0, 2}, nums2: []int{3, 0, -4}, expected: -11},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			v1 := Constructor(tt.nums1)
			v2 := Constructor(tt.nums2)
			assert.Equal(t, tt.expected, v1.dotProduct(v2), "dotProduct (two-pointer)")

			sv1 := ConstructorSparseVectorMap(tt.nums1)
			sv2 := ConstructorSparseVectorMap(tt.nums2)
			assert.Equal(t, tt.expected, sv1.dotProductMap(sv2), "dotProductMap (hashmap)")
		})
	}
}

func Test_dotProduct_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(7))
	check := func(nums1, nums2 []int) bool {
		want := 0
		for i := range nums1 {
			want += nums1[i] * nums2[i]
		}
		v1, v2 := Constructor(nums1), Constructor(nums2)
		m1, m2 := ConstructorSparseVectorMap(nums1), ConstructorSparseVectorMap(nums2)
		return assert.Equal(t, want, v1.dotProduct(v2), "%v · %v", nums1, nums2) &&
			assert.Equal(t, want, m1.dotProductMap(m2), "%v · %v (map)", nums1, nums2)
	}
	for iter := 0; iter < 3000; iter++ {
		n := 1 + r.Intn(10)
		if !check(randomInts(r, n, 0, 2), randomInts(r, n, 0, 2)) {
			return
		}
	}

	// LeetCode's limits: 10^5 entries in [0, 100], one dense and one sparse
	dense := randomInts(r, 100000, 0, 100)
	sparse := make([]int, 100000)
	for i := 0; i < 1000; i++ {
		sparse[r.Intn(100000)] = r.Intn(101)
	}
	check(dense, sparse)
	check(dense, dense)
}
