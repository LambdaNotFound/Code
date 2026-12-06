package dfs

/**
 * 339. Nested List Weight Sum
 *
 * Each integer counts its value times its depth, the number of lists around it.
 *
 * Example 1:
 * Input:  [[1,1],2,[1,1]]
 * Output: 10
 * Explanation: Four 1's at depth 2, one 2 at depth 1.
 *              1*2 + 1*2 + 2*1 + 1*2 + 1*2 = 10
 *
 * BFS by level: the depth goes up by one with each level of the queue.
 * Time: O(n) for n integers and lists in all
 * Space: O(n) for the queue
 */

type NestedInteger struct {
	isInt bool
	val   int
	list  []*NestedInteger
}

func (n *NestedInteger) IsInteger() bool           { return n.isInt }
func (n *NestedInteger) GetInteger() int           { return n.val }
func (n *NestedInteger) GetList() []*NestedInteger { return n.list }

func depthSum(nestedList []*NestedInteger) int {
	queue := make([]*NestedInteger, len(nestedList))
	copy(queue, nestedList)

	res, depth := 0, 1
	for len(queue) > 0 {
		size := len(queue) // snapshot current level
		for i := 0; i < size; i++ {
			cur := queue[0]
			queue = queue[1:]

			if cur.IsInteger() {
				res += cur.GetInteger() * depth // multiply by current depth
			} else {
				queue = append(queue, cur.GetList()...)
			}
		}
		depth++
	}

	return res
}

// depthSumDFS: the same sum by recursion, passing the depth down.
// Time: O(n)
// Space: O(d) for the recursion, d the deepest nesting
func depthSumDFS(nestedList []*NestedInteger) int {
	var dfs func(list []*NestedInteger, depth int) int
	dfs = func(list []*NestedInteger, depth int) int {
		total := 0
		for _, item := range list {
			if item.IsInteger() {
				total += item.GetInteger() * depth
			} else {
				total += dfs(item.GetList(), depth+1)
			}
		}
		return total
	}

	return dfs(nestedList, 1)
}

/**
 * 341. Flatten Nested List Iterator
 *
 * You are given a nested list of integers nestedList. Each element is either
 * an integer or a list whose elements may also be integers or other lists.
 * Implement an iterator to flatten it.
 *
 * Example 1:
 *
 * Input:  nestedList = [[1,1],2,[1,1]]
 * Output: [1,1,2,1,1]
 * Example 2:
 *
 * Input:  nestedList = [1,[4,[6]]]
 * Output: [1,4,6]
 *
 * Flatten the whole list in the constructor; Next and HasNext only walk the slice.
 * Time: constructor O(n), Next and HasNext O(1)
 * Space: O(n) for the flattened values
 */
type NestedIterator struct {
	items   []int
	current int
}

func Constructor(nestedList []*NestedInteger) *NestedIterator {
	items := []int{}
	var dfs func(list []*NestedInteger)
	dfs = func(list []*NestedInteger) {
		for _, item := range list {
			if item.IsInteger() {
				items = append(items, item.GetInteger())
			} else {
				dfs(item.GetList())
			}
		}
	}
	dfs(nestedList)

	return &NestedIterator{
		items: items,
	}
}

func (it *NestedIterator) Next() int {
	val := it.items[it.current]
	it.current++
	return val
}

func (it *NestedIterator) HasNext() bool {
	return it.current < len(it.items)
}

// NestedIteratorStack: a lazy version that flattens only as far as the next
// integer. The stack holds one frame per open list, with the position reached
// in it; HasNext pops finished lists and steps into nested ones until an
// integer is on top.
// Time: O(n) over a full iteration, so O(1) amortized per call
// Space: O(d) for d levels of nesting
type NestedIteratorStack struct {
	stack []nestedFrame
}

type nestedFrame struct {
	list []*NestedInteger
	next int // index of the next element to visit
}

func ConstructorNestedIteratorStack(nestedList []*NestedInteger) *NestedIteratorStack {
	return &NestedIteratorStack{stack: []nestedFrame{{list: nestedList}}}
}

func (it *NestedIteratorStack) Next() int {
	it.HasNext() // LeetCode calls HasNext first, but Next shouldn't rely on it
	top := &it.stack[len(it.stack)-1]
	val := top.list[top.next].GetInteger()
	top.next++
	return val
}

func (it *NestedIteratorStack) HasNext() bool {
	for len(it.stack) > 0 {
		top := &it.stack[len(it.stack)-1]
		if top.next == len(top.list) {
			it.stack = it.stack[:len(it.stack)-1] // this list is finished
			continue
		}
		item := top.list[top.next]
		if item.IsInteger() {
			return true
		}
		top.next++ // step past the list here, then into it
		it.stack = append(it.stack, nestedFrame{list: item.GetList()})
	}
	return false
}
