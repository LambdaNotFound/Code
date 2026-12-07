package linkedlist

import (
	"math/rand/v2"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_LRUCache(t *testing.T) {
	testCases := []struct {
		name     string
		capacity int
		ops      []struct {
			op  string // "get" or "put"
			key int
			val int // used only for "put"
		}
		expected []int // expected return values for "get" ops (-1 for miss); -1 sentinel for "put"
	}{
		{
			name:     "basic_get_miss",
			capacity: 2,
			ops: []struct {
				op  string
				key int
				val int
			}{
				{"get", 1, 0},
			},
			expected: []int{-1},
		},
		{
			name:     "put_then_get",
			capacity: 2,
			ops: []struct {
				op  string
				key int
				val int
			}{
				{"put", 1, 10},
				{"get", 1, 0},
			},
			expected: []int{-1, 10},
		},
		{
			name:     "evict_lru_on_capacity_exceeded",
			capacity: 2,
			ops: []struct {
				op  string
				key int
				val int
			}{
				{"put", 1, 1},
				{"put", 2, 2},
				{"put", 3, 3}, // evicts key=1 (LRU)
				{"get", 1, 0}, // miss
				{"get", 2, 0}, // hit
				{"get", 3, 0}, // hit
			},
			expected: []int{-1, -1, -1, -1, 2, 3},
		},
		{
			name:     "get_refreshes_recency",
			capacity: 2,
			ops: []struct {
				op  string
				key int
				val int
			}{
				{"put", 1, 1},
				{"put", 2, 2},
				{"get", 1, 0}, // refreshes key=1, so key=2 becomes LRU
				{"put", 3, 3}, // evicts key=2
				{"get", 1, 0}, // hit
				{"get", 2, 0}, // miss
				{"get", 3, 0}, // hit
			},
			expected: []int{-1, -1, 1, -1, 1, -1, 3},
		},
		{
			name:     "update_existing_key",
			capacity: 2,
			ops: []struct {
				op  string
				key int
				val int
			}{
				{"put", 1, 1},
				{"put", 1, 100}, // update value
				{"get", 1, 0},
			},
			expected: []int{-1, -1, 100},
		},
		{
			name:     "capacity_one",
			capacity: 1,
			ops: []struct {
				op  string
				key int
				val int
			}{
				{"put", 1, 1},
				{"put", 2, 2}, // evicts key=1
				{"get", 1, 0}, // miss
				{"get", 2, 0}, // hit
			},
			expected: []int{-1, -1, -1, 2},
		},
		{
			name:     "leetcode_example",
			capacity: 2,
			ops: []struct {
				op  string
				key int
				val int
			}{
				{"put", 1, 1},
				{"put", 2, 2},
				{"get", 1, 0}, // returns 1
				{"put", 3, 3}, // evicts key=2
				{"get", 2, 0}, // returns -1 (miss)
				{"put", 4, 4}, // evicts key=1
				{"get", 1, 0}, // returns -1 (miss)
				{"get", 3, 0}, // returns 3
				{"get", 4, 0}, // returns 4
			},
			expected: []int{-1, -1, 1, -1, -1, -1, -1, 3, 4},
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			cache := Constructor(tc.capacity)
			ei := 0
			for _, op := range tc.ops {
				if op.op == "put" {
					cache.Put(op.key, op.val)
					assert.Equal(t, -1, tc.expected[ei], "put should have sentinel -1 in expected")
				} else {
					assert.Equal(t, tc.expected[ei], cache.Get(op.key))
				}
				ei++
			}
		})
	}
}

func Test_LRUCache_matchesModel(t *testing.T) {
	// the model keeps keys in a slice, least recently used first
	r := rand.New(rand.NewPCG(146, 0))
	for trial := 0; trial < 200; trial++ {
		capacity := 1 + r.IntN(4)
		cache := Constructor(capacity)
		var order []int
		vals := map[int]int{}
		touch := func(key int) {
			if i := slices.Index(order, key); i >= 0 {
				order = slices.Delete(order, i, i+1)
			}
			order = append(order, key)
		}
		for step := 0; step < 100; step++ {
			key := r.IntN(6)
			if r.IntN(2) == 0 {
				want := -1
				if _, ok := vals[key]; ok {
					want = vals[key]
					touch(key)
				}
				assert.Equal(t, want, cache.Get(key), "trial %d step %d get %d", trial, step, key)
				continue
			}
			value := r.IntN(100)
			cache.Put(key, value)
			vals[key] = value
			touch(key)
			if len(order) > capacity {
				delete(vals, order[0])
				order = order[1:]
			}
		}
	}
}

func Test_LRUCache_largestInput(t *testing.T) {
	// LeetCode's limits: capacity 3000, keys up to 10⁴, 2 × 10⁵ calls.
	// 10⁵ puts of key i % 10001 leave the last 3000 puts, i from 97000:
	// keys 6991 to 9990, each holding 90009 + key
	cache := Constructor(3000)
	for i := 0; i < 100_000; i++ {
		cache.Put(i%10_001, i)
	}
	for i := 0; i < 100_000; i++ {
		key := i % 10_001
		want := -1
		if key >= 6_991 && key <= 9_990 {
			want = 90_009 + key
		}
		if got := cache.Get(key); got != want {
			t.Fatalf("get %d: got %d, want %d", key, got, want)
		}
	}
}
