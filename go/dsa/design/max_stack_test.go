package design

import (
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

type maxStacker interface {
	Push(int)
	Pop() int
	Top() int
	PeekMax() int
	PopMax() int
}

var maxStackSolutions = map[string]func() maxStacker{
	"dll_map": func() maxStacker { s := ConstructorMaxStack(); return &s },
	"heap":    func() maxStacker { s := ConstructorMaxStackHeap(); return &s },
}

func Test_MaxStack(t *testing.T) {
	for name, newStack := range maxStackSolutions {
		t.Run(name, func(t *testing.T) {
			t.Run("push and pop lifo order", func(t *testing.T) {
				s := newStack()
				s.Push(1)
				s.Push(2)
				s.Push(3)
				assert.Equal(t, 3, s.Pop())
				assert.Equal(t, 2, s.Pop())
				assert.Equal(t, 1, s.Pop())
			})

			t.Run("top does not remove element", func(t *testing.T) {
				s := newStack()
				s.Push(5)
				assert.Equal(t, 5, s.Top())
				assert.Equal(t, 5, s.Top())
				assert.Equal(t, 5, s.Pop())
			})

			t.Run("peek max returns largest value", func(t *testing.T) {
				s := newStack()
				s.Push(3)
				s.Push(1)
				s.Push(5)
				s.Push(2)
				assert.Equal(t, 5, s.PeekMax())
			})

			t.Run("pop max removes max from middle of stack", func(t *testing.T) {
				s := newStack()
				s.Push(1)
				s.Push(5)
				s.Push(3)
				assert.Equal(t, 5, s.PopMax())
				assert.Equal(t, 3, s.Top())
				assert.Equal(t, 3, s.PeekMax())
			})

			t.Run("duplicate values: pop max removes most recently pushed", func(t *testing.T) {
				s := newStack()
				s.Push(5)
				s.Push(1)
				s.Push(5)                      // second 5
				assert.Equal(t, 5, s.PopMax()) // removes the second (most recent) 5
				assert.Equal(t, 1, s.Top())    // 1 is now on top
				assert.Equal(t, 5, s.PeekMax())
				assert.Equal(t, 5, s.PopMax()) // removes the first 5
				assert.Equal(t, 1, s.Top())
			})

			t.Run("leetcode example", func(t *testing.T) {
				s := newStack()
				s.Push(5)
				s.Push(1)
				s.Push(5)
				assert.Equal(t, 5, s.Top())
				assert.Equal(t, 5, s.PopMax())
				assert.Equal(t, 1, s.Top())
				assert.Equal(t, 5, s.PeekMax())
				assert.Equal(t, 1, s.Pop())
				assert.Equal(t, 5, s.Top())
			})

			t.Run("pop after pop max", func(t *testing.T) {
				s := newStack()
				s.Push(2)
				s.Push(4)
				s.Push(1)
				assert.Equal(t, 4, s.PopMax())
				assert.Equal(t, 1, s.Pop())
				assert.Equal(t, 2, s.Top())
			})

			t.Run("pop takes the max, then peek max skips it", func(t *testing.T) {
				s := newStack()
				s.Push(1)
				s.Push(9)
				assert.Equal(t, 9, s.Pop()) // the heap still holds 9 until PeekMax trims it
				assert.Equal(t, 1, s.PeekMax())
				assert.Equal(t, 1, s.Top())
			})

			t.Run("negative values and values at LeetCode's limits", func(t *testing.T) {
				s := newStack()
				s.Push(-10_000_000)
				s.Push(10_000_000)
				s.Push(-1)
				assert.Equal(t, 10_000_000, s.PopMax())
				assert.Equal(t, -1, s.PeekMax())
				assert.Equal(t, -1, s.Pop())
				assert.Equal(t, -10_000_000, s.PeekMax())
			})
		})
	}
}

// Test_MaxStack_matchesModel checks both solutions against a plain slice,
// where PeekMax scans for the max and PopMax deletes its last occurrence.
func Test_MaxStack_matchesModel(t *testing.T) {
	for name, newStack := range maxStackSolutions {
		t.Run(name, func(t *testing.T) {
			r := rand.New(rand.NewSource(716))
			s := newStack()
			var model []int
			lastMax := func() int {
				at := 0
				for i, v := range model {
					if v >= model[at] {
						at = i
					}
				}
				return at
			}
			for step := 0; step < 5000; step++ {
				op := r.Intn(5)
				if len(model) == 0 || op == 0 {
					v := r.Intn(20) - 10 // small range, so duplicates are common
					s.Push(v)
					model = append(model, v)
					continue
				}
				switch op {
				case 1:
					want := model[len(model)-1]
					model = model[:len(model)-1]
					assert.Equal(t, want, s.Pop(), "step %d: Pop", step)
				case 2:
					assert.Equal(t, model[len(model)-1], s.Top(), "step %d: Top", step)
				case 3:
					assert.Equal(t, model[lastMax()], s.PeekMax(), "step %d: PeekMax", step)
				case 4:
					at := lastMax()
					want := model[at]
					model = append(model[:at], model[at+1:]...)
					assert.Equal(t, want, s.PopMax(), "step %d: PopMax", step)
				}
			}
		})
	}
}
