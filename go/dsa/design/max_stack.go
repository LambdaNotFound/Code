package design

import (
	"container/heap"
	"container/list"
	"math"
)

/**
 * 716. Max Stack
 *
 * Design a max stack that supports push, pop, top, peekMax and popMax. If
 * there is more than one maximum element, popMax removes only the top-most one.
 *
 * Doubly linked list in push order, plus a map from each value to its list
 * elements in push order, so the last one is the top-most copy.
 *
 * Time: Push, Pop, Top O(1); PeekMax, PopMax O(d) for d distinct values,
 * because Go has no tree map to keep the keys sorted
 * Space: O(n)
 */
type MaxStack struct {
	dll     *list.List
	treemap map[int][]*list.Element // value → stack of DLL nodes (handles duplicates)
}

func ConstructorMaxStack() MaxStack {
	return MaxStack{
		dll:     list.New(),
		treemap: make(map[int][]*list.Element),
	}
}

func (s *MaxStack) Push(val int) {
	elem := s.dll.PushBack(val)
	s.treemap[val] = append(s.treemap[val], elem)
}

func (s *MaxStack) Pop() int {
	elem := s.dll.Back()
	s.dll.Remove(elem)

	val := elem.Value.(int)
	nodes := s.treemap[val]
	s.treemap[val] = nodes[:len(nodes)-1]
	if len(s.treemap[val]) == 0 {
		delete(s.treemap, val)
	}
	return val
}

func (s *MaxStack) Top() int {
	return s.dll.Back().Value.(int)
}

func (s *MaxStack) PeekMax() int {
	return s.maxKey()
}

func (s *MaxStack) PopMax() int {
	maxVal := s.maxKey()
	nodes := s.treemap[maxVal]
	elem := nodes[len(nodes)-1] // most recently pushed node with this value

	s.dll.Remove(elem)
	s.treemap[maxVal] = nodes[:len(nodes)-1]
	if len(s.treemap[maxVal]) == 0 {
		delete(s.treemap, maxVal)
	}
	return maxVal
}

// maxKey returns the current maximum value in O(d) by scanning treemap keys.
// In a language with a built-in treemap this would be O(log n).
func (s *MaxStack) maxKey() int {
	maxVal := math.MinInt
	for key := range s.treemap {
		if key > maxVal {
			maxVal = key
		}
	}
	return maxVal
}

// MaxStackHeap: a stack and a max-heap over the same entries, with lazy
// deletion. Each push gets an id, and the heap breaks ties by the larger id,
// so popMax takes the top-most copy. Pop removes an entry from the stack only
// and PopMax from the heap only, marking its id removed; the other structure
// drops it when it next reaches its top. This is LeetCode's follow-up.
// Time: Push O(log n); Pop, Top O(1) amortized; PeekMax, PopMax O(log n) amortized
// Space: O(n)
type MaxStackHeap struct {
	stack   []stackEntry
	heap    stackEntryHeap
	removed map[int]bool // ids gone from one structure, still in the other
	nextID  int
}

type stackEntry struct{ val, id int }

// stackEntryHeap is a max-heap by val, then by id, for container/heap.
type stackEntryHeap []stackEntry

func (h stackEntryHeap) Len() int { return len(h) }
func (h stackEntryHeap) Less(i, j int) bool {
	if h[i].val != h[j].val {
		return h[i].val > h[j].val
	}
	return h[i].id > h[j].id
}
func (h stackEntryHeap) Swap(i, j int) { h[i], h[j] = h[j], h[i] }
func (h *stackEntryHeap) Push(x any)   { *h = append(*h, x.(stackEntry)) }
func (h *stackEntryHeap) Pop() any {
	old := *h
	last := old[len(old)-1]
	*h = old[:len(old)-1]
	return last
}

func ConstructorMaxStackHeap() MaxStackHeap {
	return MaxStackHeap{removed: make(map[int]bool)}
}

func (s *MaxStackHeap) Push(x int) {
	e := stackEntry{val: x, id: s.nextID}
	s.nextID++
	s.stack = append(s.stack, e)
	heap.Push(&s.heap, e)
}

func (s *MaxStackHeap) Pop() int {
	s.trimStack()
	e := s.stack[len(s.stack)-1]
	s.stack = s.stack[:len(s.stack)-1]
	s.removed[e.id] = true // still in the heap
	return e.val
}

func (s *MaxStackHeap) Top() int {
	s.trimStack()
	return s.stack[len(s.stack)-1].val
}

func (s *MaxStackHeap) PeekMax() int {
	s.trimHeap()
	return s.heap[0].val
}

func (s *MaxStackHeap) PopMax() int {
	s.trimHeap()
	e := heap.Pop(&s.heap).(stackEntry)
	s.removed[e.id] = true // still in the stack
	return e.val
}

// trimStack drops entries that PopMax already took, from the top of the stack.
// Each id leaves both structures once, so its mark can go too.
func (s *MaxStackHeap) trimStack() {
	for len(s.stack) > 0 && s.removed[s.stack[len(s.stack)-1].id] {
		delete(s.removed, s.stack[len(s.stack)-1].id)
		s.stack = s.stack[:len(s.stack)-1]
	}
}

// trimHeap drops entries that Pop already took, from the top of the heap.
func (s *MaxStackHeap) trimHeap() {
	for len(s.heap) > 0 && s.removed[s.heap[0].id] {
		delete(s.removed, s.heap[0].id)
		heap.Pop(&s.heap)
	}
}
