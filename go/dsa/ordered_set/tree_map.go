package orderedset

import "slices"

/**
 * TreeMap: a map whose keys are also kept in a sorted slice, the quickest
 * ordered map to write in Go, which has none in its standard library.
 * Binary search answers ceiling and floor queries:
 *
 * // Ceiling: first index where keys[i] >= target
 * i, _ := slices.BinarySearch(keys, target)
 *
 * // Floor: last index where keys[i] <= target
 * i, _ := slices.BinarySearch(keys, target+1); i--
 *
 * Put is O(n) for a new key, which shifts the slice, and O(1) for an
 * existing one; Floor and Ceil are O(log n). A balanced tree makes Put
 * O(log n) too (go/dsa/containers has a red-black TreeMap).
 */
type TreeMap struct {
	keys []int // <- sorted
	m    map[int]int
}

func (t *TreeMap) Put(k, v int) {
	if _, ok := t.m[k]; !ok {
		i, _ := slices.BinarySearch(t.keys, k)
		t.keys = slices.Insert(t.keys, i, k) // shifts keys[i:] right
	}
	t.m[k] = v
}

func (t *TreeMap) Floor(k int) (int, bool) {
	i, _ := slices.BinarySearch(t.keys, k+1)
	if i == 0 {
		return 0, false
	}
	return t.keys[i-1], true
}

func (t *TreeMap) Ceil(k int) (int, bool) {
	i, _ := slices.BinarySearch(t.keys, k)
	if i == len(t.keys) {
		return 0, false
	}
	return t.keys[i], true
}

/**
 * 1438. Longest Continuous Subarray With Absolute Diff Less Than or Equal to Limit
 *
 * window = sorted map { value: frequency }
 *
 * for each right pointer:
 *    add nums[right] to window
 *
 *    while window.max - window.min > limit:
 *        remove nums[left] from window
 *        left++
 *
 *     ans = max(ans, right - left + 1)
 *
 * The sorted map is TreeMap's idea: distinct values in a sorted slice, their
 * counts in a map, so the window's min and max are the slice's ends. Finding a
 * value is O(log d), but a value that enters or leaves the window shifts the
 * slice, O(d) for d distinct values in it. mono_queue/mono_queue.go solves
 * this in O(n) with two monotonic queues.
 *
 * Time: O(n · d), O(n²) when the values are distinct and all fit the limit;
 * a balanced tree would make it O(n log n)
 * Space: O(d)
 */
func longestSubarray(nums []int, limit int) int {
	keys := []int{}       // distinct values in the window, sorted
	freq := map[int]int{} // value -> count in the window

	insert := func(v int) {
		freq[v]++
		if freq[v] == 1 { // new key
			i, _ := slices.BinarySearch(keys, v)
			keys = slices.Insert(keys, i, v)
		}
	}

	remove := func(v int) {
		freq[v]--
		if freq[v] == 0 {
			delete(freq, v)
			i, _ := slices.BinarySearch(keys, v)
			keys = slices.Delete(keys, i, i+1)
		}
	}

	left, ans := 0, 0
	for right, num := range nums {
		insert(num)

		for keys[len(keys)-1]-keys[0] > limit {
			remove(nums[left])
			left++
		}

		ans = max(ans, right-left+1)
	}
	return ans
}
