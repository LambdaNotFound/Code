package prefixsum

import (
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_productExceptSelf(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected []int
	}{
		{name: "four_elements", nums: []int{1, 2, 3, 4}, expected: []int{24, 12, 8, 6}},
		{name: "with_zero", nums: []int{-1, 1, 0, -3, 3}, expected: []int{0, 0, 9, 0, 0}},
		{name: "single_element", nums: []int{5}, expected: []int{1}},
		{name: "two_elements", nums: []int{2, 3}, expected: []int{3, 2}},
		{name: "two_zeros", nums: []int{0, 0, 1}, expected: []int{0, 0, 0}},
		{name: "negatives", nums: []int{-2, -3, -4}, expected: []int{12, 8, 6}},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, productExceptSelf(tt.nums), "productExceptSelf")
			assert.Equal(t, tt.expected, productExceptSelfConstantSpace(tt.nums), "productExceptSelfConstantSpace")
		})
	}
}

func Test_findMaxLength(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected int
	}{
		{name: "leetcode_example1", nums: []int{0, 1}, expected: 2},
		{name: "leetcode_example2", nums: []int{0, 1, 0}, expected: 2},
		{name: "all_equal_length", nums: []int{0, 0, 0, 1, 1, 1}, expected: 6},
		{name: "partial_equal", nums: []int{0, 1, 1, 0, 1, 1, 1}, expected: 4},
		{name: "all_zeros", nums: []int{0, 0, 0}, expected: 0},
		{name: "all_ones", nums: []int{1, 1, 1}, expected: 0},
		{name: "single_zero", nums: []int{0}, expected: 0},
		{name: "empty", nums: []int{}, expected: 0},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, findMaxLength(tt.nums), "findMaxLength")
			assert.Equal(t, tt.expected, findMaxLengthAlt(tt.nums), "findMaxLengthAlt")
		})
	}
}

func Test_subarraySum(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		k        int
		expected int
	}{
		{name: "leetcode_example1", nums: []int{1, 1, 1}, k: 2, expected: 2},
		{name: "leetcode_example2", nums: []int{1, 2, 3}, k: 3, expected: 2},
		{name: "negative_numbers", nums: []int{1, -1, 0}, k: 0, expected: 3},
		{name: "four_subarrays", nums: []int{3, 4, 7, 2, -3, 1, 4, 2}, k: 7, expected: 4},
		{name: "single_element_match", nums: []int{5}, k: 5, expected: 1},
		{name: "single_element_no_match", nums: []int{5}, k: 3, expected: 0},
		{name: "all_zeros_k0", nums: []int{0, 0, 0}, k: 0, expected: 6},
		{name: "no_match", nums: []int{1, 2, 3}, k: 10, expected: 0},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, subarraySum(tt.nums, tt.k), "subarraySum")
			assert.Equal(t, tt.expected, subarraySumNaive(tt.nums, tt.k), "subarraySumNaive")
		})
	}
}

func Test_numSubarraysWithSum(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		goal     int
		expected int
	}{
		{name: "leetcode_example1", nums: []int{1, 0, 1, 0, 1}, goal: 2, expected: 4},
		{name: "leetcode_example2", nums: []int{0, 0, 0, 0, 0}, goal: 0, expected: 15},
		{name: "single_one", nums: []int{1, 0, 1}, goal: 1, expected: 4},
		{name: "goal_zero_with_ones", nums: []int{1, 1, 1}, goal: 0, expected: 0},
		{name: "goal_equals_all", nums: []int{1, 1, 1}, goal: 3, expected: 1},
		{name: "single_element_match", nums: []int{1}, goal: 1, expected: 1},
		{name: "single_element_no_match", nums: []int{0}, goal: 1, expected: 0},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, numSubarraysWithSum(tt.nums, tt.goal), "numSubarraysWithSum")
			assert.Equal(t, tt.expected, numSubarraysWithSumNaive(tt.nums, tt.goal), "numSubarraysWithSumNaive")
		})
	}
}

/**
 * 523. Continuous Subarray Sum
 *
 * Returns true when there is a subarray of length ≥ 2 whose sum is a multiple
 * of k. Uses a remainder map: equal remainders at indices i and j (j-i ≥ 2)
 * mean the subarray between them has sum divisible by k.
 *
 * Test strategy:
 *   - LeetCode canonical examples (true / true / false).
 *   - Minimum-length subarray (exactly 2 elements).
 *   - Single element — never valid regardless of value.
 *   - Two zeros — sum is 0, which is a multiple of any k.
 *   - length_1_gap_blocked: remainder repeats but the two occurrences are only
 *     one index apart (i-firstIdx == 1 < 2), so the function must return false.
 */
func Test_checkSubarraySum(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		k        int
		expected bool
	}{
		{
			// [2,4] sums to 6 = 1×6.
			name: "leetcode_example1",
			nums: []int{23, 2, 4, 6, 7}, k: 6, expected: true,
		},
		{
			// Entire array sums to 42 = 7×6.
			name: "leetcode_example2",
			nums: []int{23, 2, 6, 4, 7}, k: 6, expected: true,
		},
		{
			// No subarray of length ≥ 2 sums to a multiple of 13.
			name: "leetcode_example3_false",
			nums: []int{23, 2, 6, 4, 7}, k: 13, expected: false,
		},
		{
			// [0,0] → sum=0, multiple of any k; length=2 ≥ 2.
			name: "two_zeros_multiple_of_any_k",
			nums: []int{0, 0}, k: 7, expected: true,
		},
		{
			// Exactly two elements summing to a multiple: 3+3=6=2×3.
			name: "exact_two_elements_multiple",
			nums: []int{3, 3}, k: 3, expected: true,
		},
		{
			// Single element can never form a length-2 subarray.
			name: "single_element_never_valid",
			nums: []int{6}, k: 6, expected: false,
		},
		{
			// 1+2=3, not a multiple of 5.
			name: "two_elements_not_multiple",
			nums: []int{1, 2}, k: 5, expected: false,
		},
		{
			// Remainder 1 appears at index 1 and index 2 (gap = 1 < 2).
			// The guard i-firstIdx >= 2 must block the early return.
			name: "length_1_gap_blocked",
			nums: []int{5, 1, 5}, k: 5, expected: false,
		},
		{
			// [1,2] sums to 3 = 1×3; length=2 ≥ 2.
			name: "sum_equals_k",
			nums: []int{1, 2, 3}, k: 3, expected: true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, checkSubarraySum(tt.nums, tt.k))
		})
	}
}

func Test_checkSubarraySumNaive(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		k        int
		expected bool
	}{
		{name: "leetcode_example1", nums: []int{23, 2, 4, 6, 7}, k: 6, expected: true},
		{name: "leetcode_example2", nums: []int{23, 2, 6, 4, 7}, k: 6, expected: true},
		{name: "leetcode_example3_false", nums: []int{23, 2, 6, 4, 7}, k: 13, expected: false},
		{name: "two_elements_multiple", nums: []int{0, 0}, k: 1, expected: true},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, checkSubarraySumNaive(tt.nums, tt.k))
		})
	}
}

// Brute forces for the random checks below. Each works from the problem's
// definition, summing or multiplying every subarray directly, with no
// prefix-sum array or map.

func productExceptSelfBrute(nums []int) []int {
	answer := make([]int, len(nums))
	for i := range nums {
		answer[i] = 1
		for j, num := range nums {
			if j != i {
				answer[i] *= num
			}
		}
	}
	return answer
}

func findMaxLengthBrute(nums []int) int {
	best := 0
	for i := range nums {
		zeros, ones := 0, 0
		for j := i; j < len(nums); j++ {
			if nums[j] == 0 {
				zeros++
			} else {
				ones++
			}
			if zeros == ones {
				best = max(best, j-i+1)
			}
		}
	}
	return best
}

// subarraysSummingTo counts the subarrays that sum to k, for 560 and 930.
func subarraysSummingTo(nums []int, k int) int {
	count := 0
	for i := range nums {
		sum := 0
		for j := i; j < len(nums); j++ {
			sum += nums[j]
			if sum == k {
				count++
			}
		}
	}
	return count
}

func checkSubarraySumBrute(nums []int, k int) bool {
	for i := range nums {
		sum := nums[i]
		for j := i + 1; j < len(nums); j++ {
			sum += nums[j]
			if sum%k == 0 {
				return true
			}
		}
	}
	return false
}

func randomInts(rng *rand.Rand, n, lo, hi int) []int {
	nums := make([]int, n)
	for i := range nums {
		nums[i] = lo + rng.Intn(hi-lo+1)
	}
	return nums
}

func Test_prefixSum_matchesBrute(t *testing.T) {
	rng := rand.New(rand.NewSource(238))
	for trial := 0; trial < 500; trial++ {
		nums := randomInts(rng, 2+rng.Intn(11), -3, 3)
		want := productExceptSelfBrute(nums)
		assert.Equal(t, want, productExceptSelf(nums), "238 %v", nums)
		assert.Equal(t, want, productExceptSelfConstantSpace(nums), "238 %v", nums)

		bits := randomInts(rng, 1+rng.Intn(40), 0, 1)
		assert.Equal(t, findMaxLengthBrute(bits), findMaxLength(bits), "525 %v", bits)
		assert.Equal(t, findMaxLengthBrute(bits), findMaxLengthAlt(bits), "525 %v", bits)

		goal := rng.Intn(len(bits) + 1)
		assert.Equal(t, subarraysSummingTo(bits, goal), numSubarraysWithSum(bits, goal), "930 %v goal=%d", bits, goal)
		assert.Equal(t, subarraysSummingTo(bits, goal), numSubarraysWithSumNaive(bits, goal), "930 %v goal=%d", bits, goal)

		signed, k := randomInts(rng, 1+rng.Intn(40), -5, 5), rng.Intn(21)-10
		assert.Equal(t, subarraysSummingTo(signed, k), subarraySum(signed, k), "560 %v k=%d", signed, k)
		assert.Equal(t, subarraysSummingTo(signed, k), subarraySumNaive(signed, k), "560 %v k=%d", signed, k)

		nonNeg, mod := randomInts(rng, 1+rng.Intn(30), 0, 20), 1+rng.Intn(15)
		assert.Equal(t, checkSubarraySumBrute(nonNeg, mod), checkSubarraySum(nonNeg, mod), "523 %v k=%d", nonNeg, mod)
		assert.Equal(t, checkSubarraySumBrute(nonNeg, mod), checkSubarraySumNaive(nonNeg, mod), "523 %v k=%d", nonNeg, mod)
	}
}

func Test_prefixSum_largeInputs(t *testing.T) {
	rng := rand.New(rand.NewSource(1))

	t.Run("238_n_1e5", func(t *testing.T) {
		// Every prefix and suffix product must fit in 32 bits: ±1s and 30 twos.
		nums := make([]int, 100_000)
		for i := range nums {
			nums[i] = 1 - 2*rng.Intn(2)
		}
		for _, i := range rng.Perm(len(nums))[:30] {
			nums[i] = 2
		}
		total := 1
		for _, num := range nums {
			total *= num
		}
		want := make([]int, len(nums))
		for i, num := range nums {
			want[i] = total / num // exact: no zeros, and num divides total
		}
		assert.Equal(t, want, productExceptSelf(nums))
		assert.Equal(t, want, productExceptSelfConstantSpace(nums))

		// One zero: every answer is 0 except at the zero, which gets the
		// product of all the others.
		zeroAt := rng.Intn(len(nums))
		want = make([]int, len(nums))
		want[zeroAt] = total / nums[zeroAt]
		nums[zeroAt] = 0
		assert.Equal(t, want, productExceptSelf(nums))
		assert.Equal(t, want, productExceptSelfConstantSpace(nums))
	})

	t.Run("525_n_1e5", func(t *testing.T) {
		const n = 100_000
		nums := make([]int, n)
		for i := n / 2; i < n; i++ {
			nums[i] = 1 // n/2 zeros, then n/2 ones: the whole array
		}
		assert.Equal(t, n, findMaxLength(nums))
		assert.Equal(t, n, findMaxLengthAlt(nums))

		nums = randomInts(rng, n, 0, 1)
		assert.Equal(t, findMaxLength(nums), findMaxLengthAlt(nums))
		short := nums[:3000]
		assert.Equal(t, findMaxLengthBrute(short), findMaxLength(short))
	})

	t.Run("560_n_2e4", func(t *testing.T) {
		const n = 20_000
		zeros := make([]int, n)
		assert.Equal(t, n*(n+1)/2, subarraySum(zeros, 0)) // every subarray
		assert.Equal(t, n*(n+1)/2, subarraySumNaive(zeros, 0))

		nums := randomInts(rng, n, -1000, 1000)
		assert.Equal(t, subarraySumNaive(nums, 7), subarraySum(nums, 7))
		short := nums[:3000]
		assert.Equal(t, subarraysSummingTo(short, 7), subarraySum(short, 7))
	})

	t.Run("930_n_3e4", func(t *testing.T) {
		const n = 30_000
		zeros := make([]int, n)
		assert.Equal(t, n*(n+1)/2, numSubarraysWithSum(zeros, 0))
		ones := make([]int, n)
		for i := range ones {
			ones[i] = 1
		}
		assert.Equal(t, 1, numSubarraysWithSum(ones, n))
		assert.Equal(t, n-99, numSubarraysWithSum(ones, 100))

		nums := randomInts(rng, n, 0, 1)
		short := nums[:3000]
		assert.Equal(t, subarraysSummingTo(short, 40), numSubarraysWithSum(short, 40))
	})

	t.Run("523_n_1e5", func(t *testing.T) {
		const n = 100_000
		ones := make([]int, n)
		for i := range ones {
			ones[i] = 1
		}
		// Subarray sums are their lengths, 2..n: only the whole array is a
		// multiple of n, and nothing is a multiple of n+1.
		assert.True(t, checkSubarraySum(ones, n))
		assert.False(t, checkSubarraySum(ones, n+1))

		// Sums reach 10^14; 2^31-1 is prime and divides no L·10^9 for L <= n.
		big := make([]int, n)
		for i := range big {
			big[i] = 1_000_000_000
		}
		assert.False(t, checkSubarraySum(big, 1<<31-1))

		nums := randomInts(rng, 3000, 0, 1_000_000_000)
		assert.Equal(t, checkSubarraySumBrute(nums, 1<<31-1), checkSubarraySum(nums, 1<<31-1))
	})
}
