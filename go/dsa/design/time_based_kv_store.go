package design

import "sort"

/**
 * 981. Time Based Key-Value Store
 *
 * Implement the TimeMap class:
 *
 * TimeMap() Initializes the object of the data structure.
 * void set(String key, String value, int timestamp) Stores the key
 * key with the value value at the given time timestamp.
 *
 * String get(String key, int timestamp) Returns a value such that
 * set was called previously, with timestamp_prev <= timestamp.
 * If there are multiple such values, it returns the value associated with
 * the largest timestamp_prev. If there are no values, it returns "".
 *
 * set is called with strictly increasing timestamps, so each key's entries are
 * sorted; get binary-searches for the first entry past timestamp (the upper
 * bound) and returns the one before it.
 *
 * Time: Set O(1) amortized, Get O(log k) for k entries under the key
 * Space: O(total sets)
 */
type TimeMap struct {
	store map[string][]entry
}

type entry struct {
	timestamp int
	value     string
}

func ConstructorTimeMap() TimeMap {
	return TimeMap{
		store: make(map[string][]entry),
	}
}

func (tm *TimeMap) Set(key string, value string, timestamp int) {
	tm.store[key] = append(tm.store[key], entry{timestamp: timestamp, value: value})
}

func (tm *TimeMap) Get(key string, timestamp int) string {
	entries, found := tm.store[key]
	if !found {
		return ""
	}

	left, right := 0, len(entries)
	for left < right {
		mid := left + (right-left)/2
		if timestamp < entries[mid].timestamp {
			right = mid
		} else {
			left = mid + 1
		}
	}

	// left is now the insertion point — the answer is at left-1
	if left == 0 {
		return "" // all timestamps are greater than query
	}
	return entries[left-1].value
}

// GetByUpperBound: the same upper bound with sort.Search.
//
//	lower bound: sort.Search(n, func(i int) bool { return arr[i].timestamp >= t }) lands ON t
//	upper bound: sort.Search(n, func(i int) bool { return arr[i].timestamp > t })  lands PAST t
func (tm *TimeMap) GetByUpperBound(key string, timestamp int) string {
	arr, found := tm.store[key]
	if !found {
		return ""
	}

	index := sort.Search(len(arr), func(i int) bool {
		return arr[i].timestamp > timestamp
	})

	if index == 0 {
		return "" // target < all timestamps
	}
	return arr[index-1].value // index-1 is the floor
}
