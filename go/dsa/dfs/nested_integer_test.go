package dfs

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

// helpers to build NestedInteger trees concisely
func ni(v int) *NestedInteger {
	return &NestedInteger{isInt: true, val: v}
}

func nl(items ...*NestedInteger) *NestedInteger {
	return &NestedInteger{list: items}
}

type nestedIterator interface {
	Next() int
	HasNext() bool
}

var nestedIterators = map[string]func([]*NestedInteger) nestedIterator{
	"flatten_first": func(list []*NestedInteger) nestedIterator { return Constructor(list) },
	"lazy_stack":    func(list []*NestedInteger) nestedIterator { return ConstructorNestedIteratorStack(list) },
}

// drainIterator collects all values from the iterator.
func drainIterator(it nestedIterator) []int {
	var res []int
	for it.HasNext() {
		res = append(res, it.Next())
	}
	return res
}

// --- 339. Nested List Weight Sum ---

func Test_depthSum(t *testing.T) {
	tests := []struct {
		name       string
		nestedList []*NestedInteger
		want       int
	}{
		{
			// [[1,1],2,[1,1]] → 1*2 + 1*2 + 2*1 + 1*2 + 1*2 = 10
			name:       "example1",
			nestedList: []*NestedInteger{nl(ni(1), ni(1)), ni(2), nl(ni(1), ni(1))},
			want:       10,
		},
		{
			// [1,[4,[6]]] → 1*1 + 4*2 + 6*3 = 27
			name:       "example2",
			nestedList: []*NestedInteger{ni(1), nl(ni(4), nl(ni(6)))},
			want:       27,
		},
		{
			// [0] → 0
			name:       "example3",
			nestedList: []*NestedInteger{ni(0)},
			want:       0,
		},
		{
			// single integer at depth 1
			name:       "single integer",
			nestedList: []*NestedInteger{ni(5)},
			want:       5,
		},
		{
			// deeply nested: [[[3]]] → 3*3 = 9
			name:       "triple nested",
			nestedList: []*NestedInteger{nl(nl(ni(3)))},
			want:       9,
		},
		{
			// [-1,[-2]] → -1*1 + -2*2 = -5
			name:       "negative values",
			nestedList: []*NestedInteger{ni(-1), nl(ni(-2))},
			want:       -5,
		},
		{
			// [[],[[]],3] → 3*1 = 3; empty lists add nothing
			name:       "empty inner lists",
			nestedList: []*NestedInteger{nl(), nl(nl()), ni(3)},
			want:       3,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.want, depthSum(tt.nestedList))
			assert.Equal(t, tt.want, depthSumDFS(tt.nestedList))
		})
	}
}

// --- 341. Flatten Nested List Iterator ---

func Test_NestedIterator(t *testing.T) {
	tests := []struct {
		name       string
		nestedList []*NestedInteger
		want       []int
	}{
		{
			name:       "example1 [[1,1],2,[1,1]]",
			nestedList: []*NestedInteger{nl(ni(1), ni(1)), ni(2), nl(ni(1), ni(1))},
			want:       []int{1, 1, 2, 1, 1},
		},
		{
			name:       "example2 [1,[4,[6]]]",
			nestedList: []*NestedInteger{ni(1), nl(ni(4), nl(ni(6)))},
			want:       []int{1, 4, 6},
		},
		{
			name:       "single integer",
			nestedList: []*NestedInteger{ni(7)},
			want:       []int{7},
		},
		{
			name:       "all nested single level",
			nestedList: []*NestedInteger{nl(ni(1), ni(2)), nl(ni(3), ni(4))},
			want:       []int{1, 2, 3, 4},
		},
		{
			name:       "deeply nested [[[1,2]]]",
			nestedList: []*NestedInteger{nl(nl(ni(1), ni(2)))},
			want:       []int{1, 2},
		},
		{
			name:       "empty outer list",
			nestedList: []*NestedInteger{},
			want:       nil,
		},
		{
			name:       "list containing empty list",
			nestedList: []*NestedInteger{nl(), ni(3)},
			want:       []int{3},
		},
		{
			name:       "only empty lists [[[]],[]]",
			nestedList: []*NestedInteger{nl(nl()), nl()},
			want:       nil,
		},
		{
			name:       "empty lists between values [1,[],[[],2],[[]]]",
			nestedList: []*NestedInteger{ni(1), nl(), nl(nl(), ni(2)), nl(nl())},
			want:       []int{1, 2},
		},
	}

	for name, newIterator := range nestedIterators {
		for _, tt := range tests {
			t.Run(name+"/"+tt.name, func(t *testing.T) {
				assert.Equal(t, tt.want, drainIterator(newIterator(tt.nestedList)))
			})
		}
	}
}

func Test_NestedIterator_HasNext_idempotent(t *testing.T) {
	for name, newIterator := range nestedIterators {
		t.Run(name, func(t *testing.T) {
			it := newIterator([]*NestedInteger{ni(1), nl(), ni(2)})
			// calling HasNext multiple times without Next should not advance
			assert.True(t, it.HasNext())
			assert.True(t, it.HasNext())
			assert.Equal(t, 1, it.Next())
			assert.True(t, it.HasNext())
			assert.Equal(t, 2, it.Next())
			assert.False(t, it.HasNext())
			assert.False(t, it.HasNext())
		})
	}
}

func Test_NestedIteratorStack_NextWithoutHasNext(t *testing.T) {
	it := ConstructorNestedIteratorStack([]*NestedInteger{nl(), nl(nl(ni(1))), ni(2)})
	assert.Equal(t, 1, it.Next())
	assert.Equal(t, 2, it.Next())
	assert.False(t, it.HasNext())
}
