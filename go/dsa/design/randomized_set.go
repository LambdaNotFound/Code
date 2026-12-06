package design

import "math/rand"

/**
 * 380. Insert Delete GetRandom O(1)
 *
 * hashmap + array: the array makes getRandom one random index, and the map
 * finds a value's index, so remove can move the last element into its slot
 * and shrink the array by one.
 *
 * Time: O(1) average for each operation
 * Space: O(n)
 */

type RandomizedSet struct {
	array   []int
	indices map[int]int // val → index in array
}

func ConstructorRandomizedSet() RandomizedSet {
	return RandomizedSet{
		array:   make([]int, 0),
		indices: make(map[int]int),
	}
}

func (rs *RandomizedSet) Insert(val int) bool {
	if _, exists := rs.indices[val]; exists {
		return false
	}
	rs.array = append(rs.array, val)
	rs.indices[val] = len(rs.array) - 1
	return true
}

func (rs *RandomizedSet) Remove(val int) bool {
	idx, exists := rs.indices[val]
	if !exists {
		return false
	}

	// swap val with last element
	lastPos := len(rs.array) - 1
	if idx != lastPos {
		last := rs.array[lastPos]
		rs.array[idx] = last
		rs.indices[last] = idx
	}

	// remove last element
	rs.array = rs.array[:lastPos]
	delete(rs.indices, val)

	return true
}

func (rs *RandomizedSet) GetRandom() int {
	return rs.array[rand.Intn(len(rs.array))]
}

/**
 * 381. Insert Delete GetRandom O(1) - Duplicates allowed
 *
 * hashmap -> hashset + array: as in 380, but each value maps to the set of
 * indices holding it. When the last element is itself a copy of the value
 * being removed, remove that copy: moving it into another copy's slot and
 * then deleting that slot's index would lose a copy the array still holds.
 *
 * Time: O(1) average for each operation
 * Space: O(n)
 */
type RandomizedCollection struct {
	array   []int
	indices map[int]map[int]bool
}

func ConstructorRandomizedCollection() RandomizedCollection {
	return RandomizedCollection{
		indices: make(map[int]map[int]bool),
	}
}

func (r *RandomizedCollection) Insert(val int) bool {
	idx := len(r.array)
	r.array = append(r.array, val)

	if r.indices[val] == nil {
		r.indices[val] = make(map[int]bool)
	}
	r.indices[val][idx] = true

	return len(r.indices[val]) == 1
}

func (r *RandomizedCollection) Remove(val int) bool {
	if len(r.indices[val]) == 0 {
		return false
	}

	lastPos := len(r.array) - 1
	lastVal := r.array[lastPos]

	// Pick any index where val lives
	var idx int
	for idx = range r.indices[val] {
		break
	}

	// If lastVal == val, always pick lastPos to avoid orphaning other indices
	if lastVal == val {
		idx = lastPos
	}

	// Only swap if val is not already the last element
	if idx != lastPos {
		r.array[idx] = lastVal
		r.indices[lastVal][idx] = true
		delete(r.indices[lastVal], lastPos)
	}

	// Remove val's index entry, 1. delete key in set, 2. delete key in hashmap
	delete(r.indices[val], idx)
	if len(r.indices[val]) == 0 {
		delete(r.indices, val)
	}

	r.array = r.array[:lastPos]
	return true
}

func (r *RandomizedCollection) GetRandom() int {
	return r.array[rand.Intn(len(r.array))]
}
