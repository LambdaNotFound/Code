//! Greedy: farthest reach, BFS levels without a queue, a running balance with
//! restart, interval scheduling by end time, and a heap that undoes the worst
//! earlier choice. Each rests on an exchange argument: swapping any optimal
//! solution's choice for the greedy one never makes it worse.
//! Lines marked SLOT change from problem to problem.

use std::collections::BinaryHeap;

/// Is the last index reachable? Track the farthest reach. 55.
pub fn can_jump(nums: &[usize]) -> bool {
    let mut reach = 0;
    for (i, &v) in nums.iter().enumerate() {
        if i > reach {
            return false;
        }
        reach = reach.max(i + v);
    }
    true
}

/// Fewest jumps to the last index; BFS levels without a queue. 45, 1024.
pub fn jump(nums: &[usize]) -> usize {
    let (mut jumps, mut end, mut farthest) = (0, 0, 0);
    for (i, &v) in nums.iter().enumerate().take(nums.len().saturating_sub(1)) {
        farthest = farthest.max(i + v);
        if i == end {
            // SLOT: the level boundary
            jumps += 1;
            end = farthest;
        }
    }
    jumps
}

/// Start station for a full loop; restart after a deficit. 134.
pub fn can_complete_circuit(gas: &[i32], cost: &[i32]) -> Option<usize> {
    let (mut total, mut tank, mut start) = (0, 0, 0);
    for (i, (g, c)) in gas.iter().zip(cost).enumerate() {
        total += g - c;
        tank += g - c;
        if tank < 0 {
            (start, tank) = (i + 1, 0);
        }
    }
    (total >= 0).then_some(start)
}

/// Fewest removals to leave no overlaps; keep the earliest end. 435, 452.
pub fn erase_overlap_intervals(mut intervals: Vec<[i32; 2]>) -> usize {
    intervals.sort_unstable_by_key(|iv| iv[1]);
    let (mut removed, mut end) = (0, i32::MIN);
    for [start, stop] in intervals {
        if start >= end {
            // SLOT: > if touching intervals overlap
            end = stop;
        } else {
            removed += 1;
        }
    }
    removed
}

/// Most `[duration, deadline]` courses finishable; undo the longest. 630, 871.
/// `BinaryHeap` is a max-heap, which is what this needs.
pub fn schedule_course(mut courses: Vec<[i32; 2]>) -> usize {
    courses.sort_unstable_by_key(|c| c[1]);
    let mut taken = BinaryHeap::new();
    let mut time = 0;
    for [duration, deadline] in courses {
        taken.push(duration);
        time += duration;
        if time > deadline {
            // SLOT: when to undo, and which choice
            time -= taken.pop().unwrap_or(0);
        }
    }
    taken.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reach() {
        assert!(can_jump(&[2, 3, 1, 1, 4]));
        assert!(!can_jump(&[3, 2, 1, 0, 4]));
        assert_eq!((jump(&[2, 3, 1, 1, 4]), jump(&[0])), (2, 0));
    }

    #[test]
    fn running_balance() {
        assert_eq!(
            can_complete_circuit(&[1, 2, 3, 4, 5], &[3, 4, 5, 1, 2]),
            Some(3)
        );
        assert_eq!(can_complete_circuit(&[2, 3, 4], &[3, 4, 3]), None);
    }

    #[test]
    fn scheduling() {
        assert_eq!(
            erase_overlap_intervals(vec![[1, 2], [2, 3], [3, 4], [1, 3]]),
            1
        );
        assert_eq!(erase_overlap_intervals(vec![[1, 2]; 3]), 2);
        let courses = vec![[100, 200], [200, 1300], [1000, 1250], [2000, 3200]];
        assert_eq!(schedule_course(courses), 3);
    }
}
