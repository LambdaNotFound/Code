// Package orderedset holds the sorted container Go's standard library lacks:
// a multiset over a sorted slice, with floor and ceiling by binary search.
// Inserts and removes shift the slice, O(n); a balanced tree
// (go/dsa/containers has a red-black TreeMap) makes them O(log n). Lines
// marked SLOT change from problem to problem.
package orderedset

import (
	"cmp"
	"slices"
)

// Multiset is a sorted slice with duplicates kept. The zero value is empty
// and ready to use.
type Multiset[T cmp.Ordered] struct {
	items []T
}

// Add inserts x, keeping the slice sorted. O(n).
func (m *Multiset[T]) Add(x T) {
	i, _ := slices.BinarySearch(m.items, x)
	m.items = slices.Insert(m.items, i, x)
}

// Remove deletes one copy of x and reports whether there was one. O(n).
func (m *Multiset[T]) Remove(x T) bool {
	i, found := slices.BinarySearch(m.items, x)
	if found {
		m.items = slices.Delete(m.items, i, i+1)
	}
	return found
}

// Len returns the number of elements, counting duplicates.
func (m *Multiset[T]) Len() int { return len(m.items) }

// Min returns the smallest element; the set must not be empty.
func (m *Multiset[T]) Min() T { return m.items[0] }

// Max returns the largest element; the set must not be empty.
func (m *Multiset[T]) Max() T { return m.items[len(m.items)-1] }

// Ceiling returns the smallest element >= x. O(log n).
func (m *Multiset[T]) Ceiling(x T) (T, bool) {
	i, _ := slices.BinarySearch(m.items, x) // first index with items[i] >= x
	if i == len(m.items) {
		var zero T
		return zero, false
	}
	return m.items[i], true
}

// Floor returns the largest element <= x. O(log n).
func (m *Multiset[T]) Floor(x T) (T, bool) {
	i, found := slices.BinarySearch(m.items, x)
	if found {
		return x, true
	}
	if i == 0 {
		var zero T
		return zero, false
	}
	return m.items[i-1], true
}

// ContainsNearbyAlmostDuplicate reports whether two indices at most
// indexDiff apart hold values at most valueDiff apart. The multiset is the
// sliding window; the nearest candidate to x is the ceiling of
// x - valueDiff. 220.
func ContainsNearbyAlmostDuplicate(nums []int, indexDiff, valueDiff int) bool {
	var window Multiset[int]
	for i, x := range nums {
		if y, ok := window.Ceiling(x - valueDiff); ok && y <= x+valueDiff { // SLOT: query
			return true
		}
		window.Add(x)
		if i >= indexDiff {
			window.Remove(nums[i-indexDiff])
		}
	}
	return false
}

// LongestSubarray returns the longest subarray with max - min <= limit, the
// window's extremes read off a multiset. 1438; mono_queue does it in O(n).
func LongestSubarray(nums []int, limit int) int {
	var window Multiset[int]
	best, left := 0, 0
	for right, x := range nums {
		window.Add(x)
		for window.Max()-window.Min() > limit {
			window.Remove(nums[left])
			left++
		}
		best = max(best, right-left+1)
	}
	return best
}

// MyCalendar books half-open intervals [start, end) that must not overlap.
// Kept sorted by start, a new interval only has to be checked against its
// two neighbours. 729, 731, 715.
type MyCalendar struct {
	booked [][2]int
}

// Book adds [start, end) if it overlaps nothing already booked.
func (c *MyCalendar) Book(start, end int) bool {
	i, _ := slices.BinarySearchFunc(c.booked, start, func(iv [2]int, t int) int {
		return cmp.Compare(iv[0], t)
	})
	if i > 0 && c.booked[i-1][1] > start { // previous ends after we start
		return false
	}
	if i < len(c.booked) && c.booked[i][0] < end { // next starts before we end
		return false
	}
	c.booked = slices.Insert(c.booked, i, [2]int{start, end})
	return true
}
