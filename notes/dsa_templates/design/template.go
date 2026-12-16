// Package design holds the data-structure design templates. Each one pairs
// two structures so that every operation is fast: a map and a linked list
// (LRU cache), a slice and a map (O(1) random pick), and a map of sorted
// histories (time-based lookup). LeetCode's Go stubs name the constructor
// Constructor and return a value; these use New* and pointers, as Go code
// usually does.
package design

import (
	"container/list"
	"math/rand/v2"
	"sort"
)

// LRUCache evicts the least recently used key once it holds capacity keys.
// A map finds a key's list element in O(1). The doubly linked list keeps
// elements in use order, most recent at the front, so moving one forward and
// evicting the back are both O(1). 146; 460 (LFU) keeps one list per
// frequency.
type LRUCache struct {
	capacity int
	order    *list.List            // front = most recently used
	items    map[int]*list.Element // key → element holding an *entry
}

type entry struct{ key, value int } // the key lets eviction delete the map entry

// NewLRUCache returns an empty cache. capacity must be at least 1.
func NewLRUCache(capacity int) *LRUCache {
	return &LRUCache{capacity: capacity, order: list.New(), items: make(map[int]*list.Element)}
}

// Get returns key's value and marks it most recently used, or -1.
func (c *LRUCache) Get(key int) int {
	el, ok := c.items[key]
	if !ok {
		return -1
	}
	c.order.MoveToFront(el)
	return el.Value.(*entry).value
}

// Put sets key's value, evicting the least recently used key when full.
func (c *LRUCache) Put(key, value int) {
	if el, ok := c.items[key]; ok {
		el.Value.(*entry).value = value
		c.order.MoveToFront(el)
		return
	}
	if c.order.Len() == c.capacity {
		oldest := c.order.Back()
		c.order.Remove(oldest)
		delete(c.items, oldest.Value.(*entry).key)
	}
	c.items[key] = c.order.PushFront(&entry{key, value})
}

// RandomizedSet supports Insert, Remove and GetRandom in O(1) on average.
// The slice makes a uniform pick one random index; the map holds each value's
// index, so Remove can move the last value into the hole and shrink by one.
// 380; 381 maps each value to a set of indices.
type RandomizedSet struct {
	vals  []int
	index map[int]int // value → position in vals
}

// NewRandomizedSet returns an empty set.
func NewRandomizedSet() *RandomizedSet {
	return &RandomizedSet{index: make(map[int]int)}
}

// Insert adds val and reports whether it was absent.
func (s *RandomizedSet) Insert(val int) bool {
	if _, ok := s.index[val]; ok {
		return false
	}
	s.index[val] = len(s.vals)
	s.vals = append(s.vals, val)
	return true
}

// Remove deletes val and reports whether it was present.
func (s *RandomizedSet) Remove(val int) bool {
	i, ok := s.index[val]
	if !ok {
		return false
	}
	last := s.vals[len(s.vals)-1]
	s.vals[i], s.index[last] = last, i // move the last value into the hole
	s.vals = s.vals[:len(s.vals)-1]
	delete(s.index, val) // after the move: val may have been the last value
	return true
}

// GetRandom returns a uniformly random member; the set must be non-empty.
func (s *RandomizedSet) GetRandom() int {
	return s.vals[rand.IntN(len(s.vals))]
}

// TimeMap stores each key's values by timestamp and answers "the value at or
// before t". Timestamps arrive in increasing order, so appending keeps each
// key's history sorted and Get can binary-search it. 981; 1146 (snapshot
// array) is the same with snapshot ids.
type TimeMap struct {
	history map[string][]stamped
}

type stamped struct {
	t     int
	value string
}

// NewTimeMap returns an empty map.
func NewTimeMap() *TimeMap {
	return &TimeMap{history: make(map[string][]stamped)}
}

// Set records value for key at time t; t must exceed key's previous times.
func (m *TimeMap) Set(key, value string, t int) {
	m.history[key] = append(m.history[key], stamped{t, value})
}

// Get returns key's value at the latest time <= t, or "".
func (m *TimeMap) Get(key string, t int) string {
	h := m.history[key]
	i := sort.Search(len(h), func(i int) bool { return h[i].t > t }) // first entry after t
	if i == 0 {
		return ""
	}
	return h[i-1].value
}
