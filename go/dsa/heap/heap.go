package heap

import (
	"container/heap"
)

/*
 * Heap implementation
 *    heap.Interface = sort.Interface + Push, Pop
 *
 *    less func(i, j T) bool
 *    ... return h.less(h.items[i], h.items[j])
 */
type Heap[T comparable] struct {
	items   []T
	less    func(a, b T) bool
	deleted map[T]int
}

// container/heap interface
func (h *Heap[T]) Len() int           { return len(h.items) }
func (h *Heap[T]) Less(i, j int) bool { return h.less(h.items[i], h.items[j]) }
func (h *Heap[T]) Swap(i, j int)      { h.items[i], h.items[j] = h.items[j], h.items[i] }

/*
 * container/heap calls Swap(0, n-1) before calling your Pop()
 * — so by the time your Pop() runs, the minimum has already been swapped to the last position.
 * Your Pop() just removes it from there.
 *
 * The heap then re-heapifies items[0] downward to restore the invariant.
 */
func (h *Heap[T]) Pop() any {
	x := h.items[len(h.items)-1]
	h.items = h.items[:len(h.items)-1]
	return x
}

func (h *Heap[T]) Push(x any) { h.items = append(h.items, x.(T)) }

func (h *Heap[T]) Peek() T { return h.items[0] }

func NewHeap[T comparable](less func(a, b T) bool) *Heap[T] {
	h := &Heap[T]{less: less, deleted: make(map[T]int)}
	heap.Init(h)
	return h
}

// Delete marks val for lazy removal: it stays in the heap until it reaches
// the top and Purge drops it. O(1).
func (h *Heap[T]) Delete(val T) {
	if h.deleted == nil {
		h.deleted = make(map[T]int)
	}
	h.deleted[val]++
}

// Purge removes deleted elements from the top of the heap. Amortized O(log n).
func (h *Heap[T]) Purge() {
	for h.Len() > 0 && h.deleted[h.Peek()] > 0 {
		h.deleted[h.Peek()]--
		heap.Pop(h)
	}
}

/**
 * 3408. Design Task Manager
 *
 * Users own tasks with priorities. Initialize from tasks[i] = [userId, taskId,
 * priority]; add(userId, taskId, priority) adds a task, edit(taskId,
 * newPriority) changes one, rmv(taskId) removes one, and execTop() runs and
 * removes the task with the highest priority, the highest taskId on a tie,
 * returning its userId, or -1 when no task is left.
 *
 * A map from taskId to (userId, priority) is the truth; the heap holds
 * (priority, taskId) entries and may keep stale ones. edit pushes a fresh
 * entry and rmv only deletes from the map, so neither touches the heap's
 * old entry. execTop pops until the top entry still matches the map: lazy
 * invalidation by comparison, so a task edited away from a priority and back
 * again still runs once.
 *
 * Time: O(log n) for add and edit, O(1) for rmv, O(log n) amortized for
 * execTop, since each entry is popped at most once
 * Space: O(n + e), e the edits
 */
type TaskManager struct {
	owners map[int]taskOwner // taskId → its user and current priority
	queue  *Heap[taskEntry]  // max-heap by priority, then taskId; may hold stale entries
}

type taskOwner struct{ userID, priority int }

type taskEntry struct{ priority, taskID int }

func ConstructorTaskManager(tasks [][]int) TaskManager {
	tm := TaskManager{
		owners: make(map[int]taskOwner, len(tasks)),
		queue: NewHeap(func(a, b taskEntry) bool {
			if a.priority != b.priority {
				return a.priority > b.priority
			}
			return a.taskID > b.taskID
		}),
	}
	for _, task := range tasks {
		tm.Add(task[0], task[1], task[2])
	}
	return tm
}

func (tm *TaskManager) Add(userID, taskID, priority int) {
	tm.owners[taskID] = taskOwner{userID, priority}
	heap.Push(tm.queue, taskEntry{priority, taskID})
}

func (tm *TaskManager) Edit(taskID, newPriority int) {
	tm.owners[taskID] = taskOwner{tm.owners[taskID].userID, newPriority}
	heap.Push(tm.queue, taskEntry{newPriority, taskID}) // the old entry goes stale
}

func (tm *TaskManager) Rmv(taskID int) {
	delete(tm.owners, taskID) // its entries go stale
}

func (tm *TaskManager) ExecTop() int {
	for tm.queue.Len() > 0 {
		top := heap.Pop(tm.queue).(taskEntry)
		if owner, ok := tm.owners[top.taskID]; ok && owner.priority == top.priority {
			delete(tm.owners, top.taskID)
			return owner.userID
		}
	}
	return -1
}
