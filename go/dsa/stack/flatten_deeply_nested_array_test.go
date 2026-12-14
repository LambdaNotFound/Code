package stack

import (
	"math/rand"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_flat(t *testing.T) {
	tests := []struct {
		name string
		arr  []any
		n    int
		want []any
	}{
		{
			name: "empty array",
			arr:  []any{},
			n:    1,
			want: []any{},
		},
		{
			name: "already flat, depth 1",
			arr:  []any{1, 2, 3},
			n:    1,
			want: []any{1, 2, 3},
		},
		{
			name: "single nesting, depth 1 flattens fully",
			arr:  []any{[]any{1, 2}, 3},
			n:    1,
			want: []any{1, 2, 3},
		},
		{
			name: "double nesting, depth 1 only unwraps one level",
			arr:  []any{[]any{1, []any{2}}, 3},
			n:    1,
			want: []any{1, []any{2}, 3},
		},
		{
			name: "double nesting, depth 2 fully flattens",
			arr:  []any{[]any{1, []any{2}}, 3},
			n:    2,
			want: []any{1, 2, 3},
		},
		{
			name: "depth 0 does not flatten",
			arr:  []any{1, []any{2, []any{3}}},
			n:    0,
			want: []any{1, []any{2, []any{3}}},
		},
		{
			name: "deeply nested, depth exactly matches nesting level",
			arr:  []any{1, []any{2, []any{3, []any{4}}}},
			n:    3,
			want: []any{1, 2, 3, 4},
		},
		{
			name: "depth larger than nesting level fully flattens",
			arr:  []any{1, []any{2, []any{3}}},
			n:    100,
			want: []any{1, 2, 3},
		},
		{
			name: "multiple nested subarrays at same level",
			arr:  []any{[]any{1, 2}, []any{3, 4}, []any{5}},
			n:    1,
			want: []any{1, 2, 3, 4, 5},
		},
		{
			name: "leetcode example 1: arr=[[1,2],3,[4,[5,6]]], n=1",
			arr:  []any{[]any{1, 2}, 3, []any{4, []any{5, 6}}},
			n:    1,
			want: []any{1, 2, 3, 4, []any{5, 6}},
		},
		{
			name: "leetcode example 2: arr=[1,[2,[3,[4,[5]]]]], n=2",
			arr:  []any{1, []any{2, []any{3, []any{4, []any{5}}}}},
			n:    2,
			want: []any{1, 2, 3, []any{4, []any{5}}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.want, flat(tt.arr, tt.n), "flat")
			assert.Equal(t, tt.want, flatTokens(tt.arr, tt.n), "flatTokens")
		})
	}
}

// flatByStack flattens with an explicit stack of frames, one per array
// being walked, instead of recursion.
func flatByStack(arr []any, n int) []any {
	type frame struct {
		items    []any
		i, depth int
	}
	out := []any{}
	stack := []frame{{arr, 0, 0}}
	for len(stack) > 0 {
		top := &stack[len(stack)-1]
		if top.i == len(top.items) {
			stack = stack[:len(stack)-1]
			continue
		}
		v := top.items[top.i]
		top.i++
		if sub, ok := v.([]any); ok && top.depth < n {
			stack = append(stack, frame{sub, 0, top.depth + 1})
		} else {
			out = append(out, v)
		}
	}
	return out
}

func randNested(r *rand.Rand, depth int) []any {
	out := []any{}
	for i := 0; i < r.Intn(4); i++ {
		if depth > 0 && r.Intn(3) == 0 {
			out = append(out, randNested(r, depth-1))
		} else {
			out = append(out, r.Intn(2001)-1000)
		}
	}
	return out
}

func Test_flat_matchesStack(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	for it := 0; it < 2000; it++ {
		arr, n := randNested(r, 4), r.Intn(6)
		want := flatByStack(arr, n)
		assert.Equal(t, want, flat(arr, n), "flat %v n=%d", arr, n)
		assert.Equal(t, want, flatTokens(arr, n), "flatTokens %v n=%d", arr, n)
	}
}

func Test_flat_largeInputs(t *testing.T) {
	// LeetCode's limits: 10^5 numbers, 10^5 subarrays, depth 1000
	var nest any = []any{1}
	for i := 0; i < 999; i++ {
		nest = []any{nest}
	}
	arr := []any{nest}
	for i := 0; i < 99000; i++ {
		arr = append(arr, []any{i%2001 - 1000})
	}
	for _, n := range []int{0, 1000} {
		want := flatByStack(arr, n)
		assert.Equal(t, want, flat(arr, n), "flat n=%d", n)
		assert.Equal(t, want, flatTokens(arr, n), "flatTokens n=%d", n)
	}
	assert.Len(t, flat(arr, 1000), 99001)
}
