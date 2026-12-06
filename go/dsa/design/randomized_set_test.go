package design

import (
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_RandomizedSet(t *testing.T) {
	t.Run("insert_returns_true_for_new_value", func(t *testing.T) {
		rs := ConstructorRandomizedSet()
		assert.True(t, rs.Insert(1))
	})

	t.Run("insert_returns_false_for_duplicate", func(t *testing.T) {
		rs := ConstructorRandomizedSet()
		rs.Insert(1)
		assert.False(t, rs.Insert(1))
	})

	t.Run("remove_returns_true_for_existing_value", func(t *testing.T) {
		rs := ConstructorRandomizedSet()
		rs.Insert(1)
		assert.True(t, rs.Remove(1))
	})

	t.Run("remove_returns_false_for_missing_value", func(t *testing.T) {
		rs := ConstructorRandomizedSet()
		assert.False(t, rs.Remove(99))
	})

	t.Run("insert_after_remove_succeeds", func(t *testing.T) {
		rs := ConstructorRandomizedSet()
		rs.Insert(1)
		rs.Remove(1)
		assert.True(t, rs.Insert(1))
	})

	t.Run("get_random_returns_only_element", func(t *testing.T) {
		rs := ConstructorRandomizedSet()
		rs.Insert(42)
		// with a single element, GetRandom must always return it
		for i := 0; i < 10; i++ {
			assert.Equal(t, 42, rs.GetRandom())
		}
	})

	t.Run("get_random_returns_element_from_set", func(t *testing.T) {
		rs := ConstructorRandomizedSet()
		rs.Insert(1)
		rs.Insert(2)
		rs.Insert(3)
		allowed := map[int]bool{1: true, 2: true, 3: true}
		for i := 0; i < 20; i++ {
			assert.True(t, allowed[rs.GetRandom()])
		}
	})

	t.Run("remove_last_element_then_reinsert", func(t *testing.T) {
		rs := ConstructorRandomizedSet()
		rs.Insert(1)
		rs.Insert(2)
		rs.Remove(2) // removes last element (swap with itself)
		assert.True(t, rs.Insert(2))
	})

	t.Run("leetcode_example", func(t *testing.T) {
		rs := ConstructorRandomizedSet()
		assert.True(t, rs.Insert(1))
		assert.False(t, rs.Remove(2))
		assert.True(t, rs.Insert(2))
		assert.Contains(t, []int{1, 2}, rs.GetRandom())
		assert.True(t, rs.Remove(1))
		assert.False(t, rs.Insert(2))
		assert.Equal(t, 2, rs.GetRandom())
	})
}

func Test_RandomizedCollection(t *testing.T) {
	t.Run("insert_returns_true_for_new_value", func(t *testing.T) {
		rc := ConstructorRandomizedCollection()
		assert.True(t, rc.Insert(1))
	})

	t.Run("insert_returns_false_for_duplicate", func(t *testing.T) {
		rc := ConstructorRandomizedCollection()
		rc.Insert(1)
		assert.False(t, rc.Insert(1))
	})

	t.Run("remove_returns_false_for_missing_value", func(t *testing.T) {
		rc := ConstructorRandomizedCollection()
		assert.False(t, rc.Remove(99))
	})

	t.Run("remove_only_copy_then_absent", func(t *testing.T) {
		rc := ConstructorRandomizedCollection()
		rc.Insert(1)
		assert.True(t, rc.Remove(1))
		assert.False(t, rc.Remove(1))
	})

	t.Run("remove_swaps_non-last_element_with_last", func(t *testing.T) {
		rc := ConstructorRandomizedCollection()
		rc.Insert(1) // array=[1]
		rc.Insert(2) // array=[1,2]
		rc.Insert(3) // array=[1,2,3]
		// Remove 1 at idx=0: swaps with lastVal=3 → array=[3,2]
		assert.True(t, rc.Remove(1))
		allowed := map[int]bool{2: true, 3: true}
		for i := 0; i < 20; i++ {
			assert.True(t, allowed[rc.GetRandom()])
		}
	})

	t.Run("remove_when_last_element_is_same_value", func(t *testing.T) {
		rc := ConstructorRandomizedCollection()
		rc.Insert(1) // array=[1],   indices[1]={0}
		rc.Insert(2) // array=[1,2], indices[2]={1}
		rc.Insert(1) // array=[1,2,1], indices[1]={0,2}
		// lastPos=2, lastVal=1==val → idx forced to lastPos, no swap
		assert.True(t, rc.Remove(1))
		allowed := map[int]bool{1: true, 2: true}
		for i := 0; i < 20; i++ {
			assert.True(t, allowed[rc.GetRandom()])
		}
	})

	t.Run("get_random_returns_element_from_collection", func(t *testing.T) {
		rc := ConstructorRandomizedCollection()
		rc.Insert(1)
		rc.Insert(1)
		rc.Insert(2)
		allowed := map[int]bool{1: true, 2: true}
		for i := 0; i < 20; i++ {
			assert.True(t, allowed[rc.GetRandom()])
		}
	})
}

func Test_RandomizedCollection_leetcodeExample(t *testing.T) {
	rc := ConstructorRandomizedCollection()
	assert.True(t, rc.Insert(1))
	assert.False(t, rc.Insert(1))
	assert.True(t, rc.Insert(2))
	assert.Contains(t, []int{1, 2}, rc.GetRandom())
	assert.True(t, rc.Remove(1))
	assert.Contains(t, []int{1, 2}, rc.GetRandom())
	assert.ElementsMatch(t, []int{1, 2}, rc.array)
}

// Test_RandomizedSet_matchesModel runs random inserts and removes against a
// plain map, and after each step checks that array and indices agree.
func Test_RandomizedSet_matchesModel(t *testing.T) {
	r := rand.New(rand.NewSource(380))
	rs := ConstructorRandomizedSet()
	model := map[int]bool{}
	for step := 0; step < 3000; step++ {
		v := r.Intn(30)
		if r.Intn(2) == 0 {
			assert.Equal(t, !model[v], rs.Insert(v), "step %d: Insert(%d)", step, v)
			model[v] = true
		} else {
			assert.Equal(t, model[v], rs.Remove(v), "step %d: Remove(%d)", step, v)
			delete(model, v)
		}

		assert.Len(t, rs.array, len(model), "step %d", step)
		assert.Len(t, rs.indices, len(model), "step %d", step)
		for i, val := range rs.array {
			assert.True(t, model[val], "step %d: array holds removed %d", step, val)
			assert.Equal(t, i, rs.indices[val], "step %d: index of %d", step, val)
		}
	}
}

// Test_RandomizedCollection_matchesModel runs random inserts and removes
// against a map of counts, and after each step checks that every index in
// indices points at its value and that each value has one index per copy.
func Test_RandomizedCollection_matchesModel(t *testing.T) {
	r := rand.New(rand.NewSource(381))
	rc := ConstructorRandomizedCollection()
	counts := map[int]int{}
	total := 0
	for step := 0; step < 3000; step++ {
		v := r.Intn(8) // few values, so the last element is often a copy of v
		if r.Intn(2) == 0 {
			assert.Equal(t, counts[v] == 0, rc.Insert(v), "step %d: Insert(%d)", step, v)
			counts[v]++
			total++
		} else {
			assert.Equal(t, counts[v] > 0, rc.Remove(v), "step %d: Remove(%d)", step, v)
			if counts[v] > 0 {
				counts[v]--
				total--
			}
			if counts[v] == 0 {
				delete(counts, v)
			}
		}

		assert.Len(t, rc.array, total, "step %d", step)
		assert.Len(t, rc.indices, len(counts), "step %d: values with an index set", step)
		for val, set := range rc.indices {
			assert.Len(t, set, counts[val], "step %d: copies of %d", step, val)
			for i := range set {
				assert.Equal(t, val, rc.array[i], "step %d: indices[%d] holds %d", step, val, i)
			}
		}
	}
}
