package heap

import (
	"container/heap"
	. "gocode/dsa/types"
	"gocode/dsa/utils"
	"math/rand/v2"
	"slices"
	"sort"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_mergeKLists(t *testing.T) {
	testCases := []struct {
		name     string
		input    []*ListNode
		expected *ListNode
	}{
		{
			"case 1",
			[]*ListNode{
				utils.CreateLinkedList([]int{1, 4, 5}),
				utils.CreateLinkedList([]int{1, 3, 4}),
				utils.CreateLinkedList([]int{2, 6}),
			},
			utils.CreateLinkedList([]int{1, 1, 2, 3, 4, 4, 5, 6}),
		},
		{
			"case 2",
			[]*ListNode{},
			utils.CreateLinkedList([]int{}),
		},
		{
			"case 3",
			[]*ListNode{
				utils.CreateLinkedList([]int{}),
			},
			utils.CreateLinkedList([]int{}),
		},
		{
			"single_list",
			[]*ListNode{
				utils.CreateLinkedList([]int{1, 2, 3}),
			},
			utils.CreateLinkedList([]int{1, 2, 3}),
		},
		{
			"single_element_lists",
			[]*ListNode{
				utils.CreateLinkedList([]int{3}),
				utils.CreateLinkedList([]int{1}),
				utils.CreateLinkedList([]int{2}),
			},
			utils.CreateLinkedList([]int{1, 2, 3}),
		},
		{
			"already_sorted",
			[]*ListNode{
				utils.CreateLinkedList([]int{1, 2}),
				utils.CreateLinkedList([]int{3, 4}),
			},
			utils.CreateLinkedList([]int{1, 2, 3, 4}),
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := mergeKLists(tc.input)
			equal := utils.VerifyLinkedLists(tc.expected, result)
			assert.Equal(t, true, equal)
		})
	}
}

func Test_kClosest(t *testing.T) {
	tests := []struct {
		name     string
		points   [][]int
		k        int
		expected [][]int
	}{
		{
			name:     "basic_case",
			points:   [][]int{{1, 3}, {-2, 2}},
			k:        1,
			expected: [][]int{{-2, 2}},
		},
		{
			name:     "two_closest",
			points:   [][]int{{3, 3}, {5, -1}, {-2, 4}},
			k:        2,
			expected: [][]int{{3, 3}, {-2, 4}},
		},
		{
			name:     "all_points",
			points:   [][]int{{2, 2}, {1, 1}, {0, 0}},
			k:        3,
			expected: [][]int{{2, 2}, {1, 1}, {0, 0}}, // any order
		},
		{
			name:     "single_point",
			points:   [][]int{{10, 10}},
			k:        1,
			expected: [][]int{{10, 10}},
		},
		{
			name:     "origin_point",
			points:   [][]int{{0, 0}, {1, 1}},
			k:        1,
			expected: [][]int{{0, 0}},
		},
		{
			name:     "negatives_are_closer",
			points:   [][]int{{-1, -1}, {5, 5}, {2, 2}},
			k:        1,
			expected: [][]int{{-1, -1}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			result := kClosest(tt.points, tt.k)

			// Since order of closest points can vary, we check via sets
			assert.Equal(t, len(tt.expected), len(result))

			// convert slices to maps for comparison
			toMap := func(points [][]int) map[[2]int]bool {
				m := make(map[[2]int]bool)
				for _, p := range points {
					m[[2]int{p[0], p[1]}] = true
				}
				return m
			}

			gotMap := toMap(result)
			wantMap := toMap(tt.expected)
			assert.Equal(t, wantMap, gotMap)
		})
	}
}

func Test_MedianFinder(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		expected []float64 // expected median after each AddNum
	}{
		{
			name:     "single",
			nums:     []int{1},
			expected: []float64{1},
		},
		{
			name:     "two",
			nums:     []int{1, 2},
			expected: []float64{1, 1.5},
		},
		{
			name:     "three",
			nums:     []int{1, 2, 3},
			expected: []float64{1, 1.5, 2},
		},
		{
			name:     "four",
			nums:     []int{1, 2, 3, 4},
			expected: []float64{1, 1.5, 2, 2.5},
		},
		{
			name:     "reverse_order",
			nums:     []int{4, 3, 2, 1},
			expected: []float64{4, 3.5, 3, 2.5},
		},
		{
			name:     "duplicates",
			nums:     []int{2, 2, 2, 2},
			expected: []float64{2, 2, 2, 2},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			mf := Constructor()
			for i, num := range tt.nums {
				mf.AddNum(num)
				assert.InDelta(t, tt.expected[i], mf.FindMedian(), 1e-9,
					"median after AddNum(%d) at index %d", num, i)
			}
		})
	}
}

// ---------------------------------------------------------------------------
// 480. Sliding Window Median
//
// Both implementations (lazy-deletion two-heap and insertion-sort naive) are
// driven with the same table so they stay in sync.
//
// Test strategy:
//   - LeetCode canonical example (odd k=3, mix of positives and negatives).
//   - k=1: every element is trivially its own median.
//   - k=2 (even): result is always the average of two adjacent elements.
//   - k=len(nums): single window — one median for the entire array.
//   - All-same values: median equals that value regardless of k.
//   - Two elements, even k: straightforward average.
//   - Negatives only: ensures heap ordering works below zero.
//   - All-duplicate odd k: median stays constant throughout.
//   - Large identical values (even k): validates float arithmetic on big ints.
//
// ---------------------------------------------------------------------------
func Test_medianSlidingWindow(t *testing.T) {
	tests := []struct {
		name     string
		nums     []int
		k        int
		expected []float64
	}{
		{
			// [1,3,-1]→1, [3,-1,-3]→-1, [-1,-3,5]→-1, [-3,5,3]→3, [5,3,6]→5, [3,6,7]→6
			name:     "leetcode_example1_odd_k",
			nums:     []int{1, 3, -1, -3, 5, 3, 6, 7},
			k:        3,
			expected: []float64{1, -1, -1, 3, 5, 6},
		},
		{
			// k=1: each element is its own single-element window.
			name:     "k1_trivial_each_element_is_median",
			nums:     []int{5, 3, 1, 2, 4},
			k:        1,
			expected: []float64{5, 3, 1, 2, 4},
		},
		{
			// k=2 (even): median = (a+b)/2.0 for each adjacent pair.
			name:     "k2_even_window_averages",
			nums:     []int{1, 2, 3, 4},
			k:        2,
			expected: []float64{1.5, 2.5, 3.5},
		},
		{
			// k == len(nums): exactly one window covering the whole array.
			// sorted [1,2,3,4] → median = (2+3)/2 = 2.5
			name:     "k_equals_array_length",
			nums:     []int{3, 1, 2, 4},
			k:        4,
			expected: []float64{2.5},
		},
		{
			// All values identical — median is always that value.
			name:     "all_same_values_even_k",
			nums:     []int{5, 5, 5, 5},
			k:        2,
			expected: []float64{5, 5, 5},
		},
		{
			// Two elements, even k=2: one window, average of the two.
			name:     "two_elements_k2",
			nums:     []int{2, 1},
			k:        2,
			expected: []float64{1.5},
		},
		{
			// Negative numbers only, odd k=3.
			// [-7,-1,-5]→-5, [-1,-5,-2]→-2
			name:     "negatives_only_odd_k",
			nums:     []int{-7, -1, -5, -2},
			k:        3,
			expected: []float64{-5, -2},
		},
		{
			// All duplicates, odd k=3: median stays at 1 for every window.
			name:     "all_duplicates_odd_k",
			nums:     []int{1, 1, 1, 1, 1},
			k:        3,
			expected: []float64{1, 1, 1},
		},
		{
			// Two identical large integers, even k=2.
			// (2147483647 + 2147483647) / 2 = 2147483647 — no integer overflow in float.
			name:     "large_identical_values_even_k",
			nums:     []int{2147483647, 2147483647},
			k:        2,
			expected: []float64{2147483647},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := medianSlidingWindow(tt.nums, tt.k)
			assert.Equal(t, len(tt.expected), len(got), "result length mismatch")
			for i := range tt.expected {
				assert.InDelta(t, tt.expected[i], got[i], 1e-9,
					"window %d: medianSlidingWindow", i)
			}

			gotNaive := medianSlidingWindowInsertion(tt.nums, tt.k)
			assert.Equal(t, len(tt.expected), len(gotNaive), "naive result length mismatch")
			for i := range tt.expected {
				assert.InDelta(t, tt.expected[i], gotNaive[i], 1e-9,
					"window %d: medianSlidingWindowInsertion", i)
			}
		})
	}
}

func Test_Heap(t *testing.T) {
	t.Run("min_heap_push_peek_len_pop", func(t *testing.T) {
		h := NewHeap(func(a, b int) bool { return a < b })
		assert.Equal(t, 0, h.Len())

		heap.Push(h, 5)
		heap.Push(h, 2)
		heap.Push(h, 8)
		heap.Push(h, 1)

		assert.Equal(t, 4, h.Len())
		assert.Equal(t, 1, h.Peek()) // min at top

		v := heap.Pop(h).(int)
		assert.Equal(t, 1, v)
		assert.Equal(t, 3, h.Len())
		assert.Equal(t, 2, h.Peek())

		v = heap.Pop(h).(int)
		assert.Equal(t, 2, v)
		v = heap.Pop(h).(int)
		assert.Equal(t, 5, v)
		v = heap.Pop(h).(int)
		assert.Equal(t, 8, v)
		assert.Equal(t, 0, h.Len())
	})

	t.Run("max_heap_push_peek_pop", func(t *testing.T) {
		h := NewHeap(func(a, b int) bool { return a > b })
		heap.Push(h, 3)
		heap.Push(h, 10)
		heap.Push(h, 7)

		assert.Equal(t, 10, h.Peek()) // max at top

		v := heap.Pop(h).(int)
		assert.Equal(t, 10, v)
		assert.Equal(t, 7, h.Peek())
	})

	t.Run("single_element_pop", func(t *testing.T) {
		h := NewHeap(func(a, b int) bool { return a < b })
		heap.Push(h, 42)
		assert.Equal(t, 1, h.Len())
		v := heap.Pop(h).(int)
		assert.Equal(t, 42, v)
		assert.Equal(t, 0, h.Len())
	})

	t.Run("duplicates", func(t *testing.T) {
		h := NewHeap(func(a, b int) bool { return a < b })
		heap.Push(h, 3)
		heap.Push(h, 3)
		heap.Push(h, 3)
		assert.Equal(t, 3, h.Len())
		assert.Equal(t, 3, h.Peek())
		heap.Pop(h)
		assert.Equal(t, 2, h.Len())
	})

	t.Run("delete_and_purge", func(t *testing.T) {
		h := NewHeap(func(a, b int) bool { return a < b })
		heap.Push(h, 1)
		heap.Push(h, 2)
		heap.Push(h, 3)

		// Mark 1 for lazy deletion; after Purge, 2 should be at the top.
		h.Delete(1)
		h.Purge()
		assert.Equal(t, 2, h.Peek())

		// Delete a middle element; top should stay 2 until it's popped.
		h.Delete(3)
		h.Purge()
		assert.Equal(t, 2, h.Peek())
		assert.Equal(t, 2, h.Len())

		// Pop 2, then Purge removes lazy-deleted 3.
		v := heap.Pop(h).(int)
		assert.Equal(t, 2, v)
		h.Purge()
		assert.Equal(t, 0, h.Len())
	})

	t.Run("purge_noop_when_empty", func(t *testing.T) {
		h := NewHeap(func(a, b int) bool { return a < b })
		h.Purge() // should not panic on empty heap
		assert.Equal(t, 0, h.Len())
	})

	t.Run("delete_on_heap_without_newheap_initializes_map", func(t *testing.T) {
		// Heap created directly (not via NewHeap) has a nil deleted map;
		// Delete must initialize it on first call.
		h := &Heap[int]{less: func(a, b int) bool { return a < b }}
		heap.Push(h, 5)
		heap.Push(h, 3)
		h.Delete(3) // triggers the nil-deleted-map branch
		h.Purge()
		assert.Equal(t, 1, h.Len())
		assert.Equal(t, 5, h.Peek())
	})
}

func Test_TaskManager(t *testing.T) {
	// LeetCode's example
	tm := ConstructorTaskManager([][]int{{1, 101, 10}, {2, 102, 20}, {3, 103, 15}})
	tm.Add(4, 104, 5)
	tm.Edit(102, 8)
	assert.Equal(t, 3, tm.ExecTop()) // 103 at 15 now leads
	tm.Rmv(101)
	tm.Add(5, 105, 15)
	assert.Equal(t, 5, tm.ExecTop()) // 105 at 15
	assert.Equal(t, 2, tm.ExecTop()) // 102 at 8
	assert.Equal(t, 4, tm.ExecTop()) // 104 at 5
	assert.Equal(t, -1, tm.ExecTop())

	// a task edited away from a priority and back runs once
	back := ConstructorTaskManager([][]int{{7, 1, 5}})
	back.Edit(1, 9)
	back.Edit(1, 5)
	assert.Equal(t, 7, back.ExecTop())
	assert.Equal(t, -1, back.ExecTop())
}

func Test_TaskManager_matchesModel(t *testing.T) {
	// a plain map is the model: execTop scans it for the best (priority, taskId)
	r := rand.New(rand.NewPCG(3408, 0))
	for trial := 0; trial < 100; trial++ {
		model := map[int][2]int{} // taskId → (userId, priority)
		tm := ConstructorTaskManager(nil)
		for step := 0; step < 60; step++ {
			taskID := r.IntN(8) // small ids, so removed tasks come back
			_, exists := model[taskID]
			switch op := r.IntN(4); {
			case op == 0 && !exists:
				user, priority := r.IntN(5), r.IntN(4)
				model[taskID] = [2]int{user, priority}
				tm.Add(user, taskID, priority)
			case op == 1 && exists:
				priority := r.IntN(4)
				model[taskID] = [2]int{model[taskID][0], priority}
				tm.Edit(taskID, priority)
			case op == 2 && exists:
				delete(model, taskID)
				tm.Rmv(taskID)
			case op == 3:
				want, best := -1, [2]int{-1, -1} // (priority, taskId)
				for id, owner := range model {
					if owner[1] > best[0] || (owner[1] == best[0] && id > best[1]) {
						best, want = [2]int{owner[1], id}, owner[0]
					}
				}
				if want != -1 {
					delete(model, best[1])
				}
				assert.Equal(t, want, tm.ExecTop(), "trial %d step %d", trial, step)
			}
		}
	}
}

func Test_mergeKLists_matchesSorting(t *testing.T) {
	r := rand.New(rand.NewPCG(23, 0))
	for trial := 0; trial < 200; trial++ {
		var lists []*ListNode
		var all []int
		for range r.IntN(6) {
			vals := make([]int, r.IntN(6))
			for i := range vals {
				vals[i] = r.IntN(21) - 10
			}
			slices.Sort(vals)
			all = append(all, vals...)
			lists = append(lists, utils.CreateLinkedList(vals))
		}
		slices.Sort(all)
		var got []int
		for node := mergeKLists(lists); node != nil; node = node.Next {
			got = append(got, node.Val)
		}
		assert.Equal(t, all, got)
	}
}

func Test_kClosest_matchesSorting(t *testing.T) {
	// ties at the kth distance make several answers right, so compare distances
	r := rand.New(rand.NewPCG(973, 0))
	for trial := 0; trial < 200; trial++ {
		points := make([][]int, 1+r.IntN(10))
		for i := range points {
			points[i] = []int{r.IntN(11) - 5, r.IntN(11) - 5}
		}
		k := 1 + r.IntN(len(points))
		dists := make([]int, len(points))
		for i, p := range points {
			dists[i] = p[0]*p[0] + p[1]*p[1]
		}
		slices.Sort(dists)
		var got []int
		for _, p := range kClosest(points, k) {
			got = append(got, p[0]*p[0]+p[1]*p[1])
		}
		slices.Sort(got)
		assert.Equal(t, dists[:k], got, "%v k=%d", points, k)
	}
}

func Test_MedianFinder_matchesSorting(t *testing.T) {
	r := rand.New(rand.NewPCG(295, 0))
	for trial := 0; trial < 50; trial++ {
		mf := Constructor()
		var seen []int
		for range 1 + r.IntN(30) {
			num := r.IntN(21) - 10
			mf.AddNum(num)
			seen = append(seen, num)
			sorted := slices.Sorted(slices.Values(seen))
			n := len(sorted)
			want := float64(sorted[n/2])
			if n%2 == 0 {
				want = float64(sorted[n/2-1]+sorted[n/2]) / 2
			}
			assert.Equal(t, want, mf.FindMedian(), "%v", seen)
		}
	}
	// LeetCode's 5 × 10⁴ calls, in rising order: the median of 0..n-1
	mf := Constructor()
	for i := 0; i < 50_000; i++ {
		mf.AddNum(i)
	}
	assert.Equal(t, 24_999.5, mf.FindMedian())
}

func Test_medianSlidingWindow_matchesNaive(t *testing.T) {
	// many duplicates, so removals often match the other half's top
	r := rand.New(rand.NewPCG(480, 0))
	for trial := 0; trial < 300; trial++ {
		nums := make([]int, 1+r.IntN(15))
		for i := range nums {
			nums[i] = r.IntN(5)
		}
		k := 1 + r.IntN(len(nums))
		assert.Equal(t, medianSlidingWindowInsertion(nums, k), medianSlidingWindow(nums, k), "%v k=%d", nums, k)
	}
}

func Test_medianSlidingWindow_largestInput(t *testing.T) {
	// LeetCode's 10⁵ numbers at the top of the int32 range, window 5 × 10⁴:
	// each window holds consecutive values, so its median is known, and the
	// sum of the two middle values must not overflow
	n, k := 100_000, 50_000
	nums := make([]int, n)
	for i := range nums {
		nums[i] = 2_147_483_647 - n + i
	}
	got := medianSlidingWindow(nums, k)
	assert.Len(t, got, n-k+1)
	for i, median := range got {
		want := float64(nums[i]) + float64(k-1)/2
		if median != want {
			t.Fatalf("window %d: got %v, want %v", i, median, want)
		}
	}
	sort.Float64s(got) // the medians rise one by one
	assert.Equal(t, float64(nums[0])+float64(k-1)/2, got[0])
}
