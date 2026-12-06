package design

import (
	"math"
	"math/rand"
	"slices"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_MinStack(t *testing.T) {
	t.Run("leetcode_example", func(t *testing.T) {
		stack := ConstructorMinStack()
		stack.Push(-2)
		stack.Push(0)
		stack.Push(-3)
		assert.Equal(t, -3, stack.GetMin())
		stack.Pop()
		assert.Equal(t, 0, stack.Top())
		assert.Equal(t, -2, stack.GetMin())
	})

	t.Run("duplicate_minimum_survives_one_pop", func(t *testing.T) {
		// with < instead of <=, the second 0 would not reach mins, and popping
		// it would drop the only 0 there
		stack := ConstructorMinStack()
		stack.Push(0)
		stack.Push(1)
		stack.Push(0)
		stack.Pop()
		assert.Equal(t, 0, stack.GetMin())
		stack.Pop()
		assert.Equal(t, 0, stack.GetMin())
	})

	t.Run("ascending_pushes_keep_first_minimum", func(t *testing.T) {
		stack := ConstructorMinStack()
		for _, v := range []int{1, 2, 3} {
			stack.Push(v)
		}
		assert.Equal(t, 1, stack.GetMin())
		stack.Pop()
		stack.Pop()
		assert.Equal(t, 1, stack.GetMin())
		assert.Equal(t, 1, stack.Top())
	})

	t.Run("descending_pushes_restore_minimum_on_pop", func(t *testing.T) {
		stack := ConstructorMinStack()
		for _, v := range []int{3, 2, 1} {
			stack.Push(v)
		}
		assert.Equal(t, 1, stack.GetMin())
		stack.Pop()
		assert.Equal(t, 2, stack.GetMin())
		stack.Pop()
		assert.Equal(t, 3, stack.GetMin())
	})

	t.Run("int32_limits", func(t *testing.T) {
		stack := ConstructorMinStack()
		stack.Push(math.MaxInt32)
		stack.Push(math.MinInt32)
		assert.Equal(t, math.MinInt32, stack.GetMin())
		stack.Pop()
		assert.Equal(t, math.MaxInt32, stack.GetMin())
	})
}

// Test_MinStack_matchesScan checks GetMin against a scan of a plain slice.
func Test_MinStack_matchesScan(t *testing.T) {
	r := rand.New(rand.NewSource(155))
	stack := ConstructorMinStack()
	var model []int
	for step := 0; step < 2000; step++ {
		if len(model) == 0 || r.Intn(2) == 0 {
			v := r.Intn(10) - 5
			stack.Push(v)
			model = append(model, v)
		} else {
			stack.Pop()
			model = model[:len(model)-1]
		}
		if len(model) > 0 {
			assert.Equal(t, model[len(model)-1], stack.Top(), "step %d", step)
			assert.Equal(t, slices.Min(model), stack.GetMin(), "step %d", step)
		}
	}
}
