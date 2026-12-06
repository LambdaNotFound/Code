package design

/**
 * 303. Range Sum Query - Immutable
 *
 * Prefix sums: prefixSum[i] is the sum of nums[:i], so a range sum is one
 * subtraction.
 *
 * Time: constructor O(n), SumRange O(1)
 * Space: O(n)
 */
type NumArray struct {
	prefixSum []int
}

func ConstructorNumArray(nums []int) NumArray {
	prefixSum := make([]int, len(nums)+1)
	for i, num := range nums {
		prefixSum[i+1] = prefixSum[i] + num
	}
	return NumArray{prefixSum: prefixSum}
}

func (na *NumArray) SumRange(left int, right int) int {
	return na.prefixSum[right+1] - na.prefixSum[left]
}
