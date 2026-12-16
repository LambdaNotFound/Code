// Package counting holds the counting templates: Boyer–Moore majority vote,
// its n/3 generalization, and bucketing values by frequency. Lines marked
// SLOT change from problem to problem.
package counting

// MajorityElement returns the value that fills more than half of nums.
// Boyer–Moore voting: pair each vote for the candidate with one against;
// only a majority value can survive every pairing. O(n) time, O(1) space.
// When a majority isn't guaranteed, count the candidate in a second pass.
// 169, 1150.
func MajorityElement(nums []int) int {
	candidate, count := 0, 0
	for _, v := range nums {
		if count == 0 {
			candidate = v
		}
		if v == candidate {
			count++
		} else {
			count--
		}
	}
	return candidate
}

// MajorityElements returns every value that appears more than n/3 times.
// At most two can, so keep two candidates and cancel triples of distinct
// values, then confirm both candidates with a second pass. For n/k, keep
// k-1 candidates. 229.
func MajorityElements(nums []int) []int {
	c1, c2, n1, n2 := 0, 1, 0, 0 // distinct starting candidates
	for _, v := range nums {
		switch {
		case v == c1:
			n1++
		case v == c2:
			n2++
		case n1 == 0:
			c1, n1 = v, 1
		case n2 == 0:
			c2, n2 = v, 1
		default:
			n1--
			n2--
		}
	}
	var res []int
	for _, c := range []int{c1, c2} {
		count := 0
		for _, v := range nums {
			if v == c {
				count++
			}
		}
		if count > len(nums)/3 { // SLOT: the threshold
			res = append(res, c)
		}
	}
	return res
}

// TopKFrequent returns the k most frequent values in O(n): count with a map,
// put each value in the bucket for its count (a count is at most n), and
// read the buckets from the highest. Values with equal counts come out in
// map order. 347, 451; 692 sorts within a bucket.
func TopKFrequent(nums []int, k int) []int {
	freq := make(map[int]int)
	for _, v := range nums {
		freq[v]++ // SLOT: what to count
	}
	buckets := make([][]int, len(nums)+1)
	for v, c := range freq {
		buckets[c] = append(buckets[c], v)
	}
	res := make([]int, 0, k)
	for c := len(buckets) - 1; c > 0 && len(res) < k; c-- {
		res = append(res, buckets[c]...)
	}
	return res[:k]
}
