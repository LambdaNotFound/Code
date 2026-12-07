//! LeetCode heap problems: design task manager
//!
//! Go's heap.go also holds a generic Heap[T] for container/heap; Rust's
//! std::collections::BinaryHeap takes its place, so only the task manager is
//! translated.

use std::collections::{BinaryHeap, HashMap};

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
 * (priority, taskId) pairs, whose tuple order is exactly "highest priority,
 * then highest taskId", and may keep stale ones. edit pushes a fresh pair and
 * rmv only deletes from the map. exec_top pops until the top pair still
 * matches the map: lazy invalidation by comparison, so a task edited away
 * from a priority and back again still runs once.
 *
 * Time: O(log n) for add and edit, O(1) for rmv, O(log n) amortized for
 * exec_top, since each pair is popped at most once
 * Space: O(n + e), e the edits
 * translated from go/dsa/heap/heap.go
 */
pub struct TaskManager {
    owners: HashMap<i32, (i32, i32)>, // taskId → (userId, priority)
    queue: BinaryHeap<(i32, i32)>,    // (priority, taskId); may hold stale pairs
}

impl TaskManager {
    pub fn new(tasks: Vec<Vec<i32>>) -> Self {
        let mut tm = TaskManager {
            owners: HashMap::with_capacity(tasks.len()),
            queue: BinaryHeap::new(),
        };
        for task in tasks {
            tm.add(task[0], task[1], task[2]);
        }
        tm
    }

    pub fn add(&mut self, user_id: i32, task_id: i32, priority: i32) {
        self.owners.insert(task_id, (user_id, priority));
        self.queue.push((priority, task_id));
    }

    pub fn edit(&mut self, task_id: i32, new_priority: i32) {
        if let Some(owner) = self.owners.get_mut(&task_id) {
            owner.1 = new_priority;
            self.queue.push((new_priority, task_id)); // the old pair goes stale
        }
    }

    pub fn rmv(&mut self, task_id: i32) {
        self.owners.remove(&task_id); // its pairs go stale
    }

    pub fn exec_top(&mut self) -> i32 {
        while let Some((priority, task_id)) = self.queue.pop() {
            if let Some(&(user_id, current)) = self.owners.get(&task_id)
                && current == priority
            {
                self.owners.remove(&task_id);
                return user_id;
            }
        }
        -1
    }
}

/**
 * Tests: Go's calls from go/dsa/heap/heap_test.go, and random operations
 * against a plain map model.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: u64) -> impl FnMut(u64) -> u64 {
        let mut state = seed;
        move |n| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        }
    }

    #[test]
    fn task_manager() {
        // same calls as Test_TaskManager in go/dsa/heap/heap_test.go: LeetCode's example
        let mut tm = TaskManager::new(vec![vec![1, 101, 10], vec![2, 102, 20], vec![3, 103, 15]]);
        tm.add(4, 104, 5);
        tm.edit(102, 8);
        assert_eq!(tm.exec_top(), 3); // 103 at 15 now leads
        tm.rmv(101);
        tm.add(5, 105, 15);
        assert_eq!(tm.exec_top(), 5);
        assert_eq!(tm.exec_top(), 2);
        assert_eq!(tm.exec_top(), 4);
        assert_eq!(tm.exec_top(), -1);

        // a task edited away from a priority and back runs once
        let mut back = TaskManager::new(vec![vec![7, 1, 5]]);
        back.edit(1, 9);
        back.edit(1, 5);
        assert_eq!(back.exec_top(), 7);
        assert_eq!(back.exec_top(), -1);
    }

    #[test]
    fn task_manager_matches_model() {
        let mut next = lcg(3408);
        for _ in 0..100 {
            let mut model: HashMap<i32, (i32, i32)> = HashMap::new();
            let mut tm = TaskManager::new(vec![]);
            for _ in 0..60 {
                let task = next(8) as i32; // small ids, so removed tasks come back
                let exists = model.contains_key(&task);
                match next(4) {
                    0 if !exists => {
                        let (user, priority) = (next(5) as i32, next(4) as i32);
                        model.insert(task, (user, priority));
                        tm.add(user, task, priority);
                    }
                    1 if exists => {
                        let priority = next(4) as i32;
                        model.get_mut(&task).expect("exists").1 = priority;
                        tm.edit(task, priority);
                    }
                    2 if exists => {
                        model.remove(&task);
                        tm.rmv(task);
                    }
                    3 => {
                        let best = model
                            .iter()
                            .map(|(&id, &(_, priority))| (priority, id))
                            .max();
                        let want = best.map_or(-1, |(_, id)| model.remove(&id).expect("listed").0);
                        assert_eq!(tm.exec_top(), want);
                    }
                    _ => {}
                }
            }
        }
    }
}
