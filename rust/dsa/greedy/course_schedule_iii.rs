//! LeetCode greedy problems: course schedule III

use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    /**
     * 630. Course Schedule III
     *
     * courses[i] = [duration, lastDay]: course i takes duration days, one course
     * at a time, and must be finished by lastDay. Return the most courses you
     * can take.
     *
     * Greedy + max-heap
     *
     * Sort courses by their end day. Iterate through them, always taking the
     * current course and pushing its duration into a max-heap. If the total
     * time exceeds the current course's deadline, drop the course with the
     * longest duration (top of the max-heap). The number of courses remaining
     * in the heap is the maximum count. Rust's BinaryHeap is a max-heap, so it
     * takes the durations as they are.
     *
     * Dropping the longest course frees the most time for one lost course, and
     * the total fits again at once: the dropped course is at least as long as
     * the current one, so the total is back to at most what it was before,
     * which met an earlier deadline.
     *
     * Time: O(n log n)
     * Space: O(n) for the heap
     * translated from go/dsa/greedy/course_schedule_iii.go
     */
    pub fn schedule_course(mut courses: Vec<Vec<i32>>) -> i32 {
        courses.sort_unstable_by_key(|course| course[1]);
        let (mut day, mut taken) = (0, BinaryHeap::new());
        for course in &courses {
            let (duration, last_day) = (course[0], course[1]);
            taken.push(duration);
            day += duration;
            if day > last_day {
                day -= taken.pop().unwrap_or(0); // drop the longest course taken so far
            }
        }
        taken.len() as i32
    }
}

/**
 * Tests: Go's cases from go/dsa/greedy/course_schedule_iii_test.go, a check
 * against trying every set of courses, and LeetCode's most courses.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_course() {
        // same cases as Test_scheduleCourse in go/dsa/greedy/course_schedule_iii_test.go
        let cases: [(&[[i32; 2]], i32); 10] = [
            (&[[100, 200], [200, 1300], [1000, 1250], [2000, 3200]], 3),
            (&[[1, 2], [2, 3], [3, 4]], 2),
            (&[[3, 2], [4, 3]], 0),
            (&[[5, 5], [4, 6], [2, 6]], 2),
            (&[[3, 2], [4, 3], [2, 4], [1, 100]], 2),
            (&[], 0),
            (&[[5, 10]], 1),
            (&[[10, 5]], 0),
            (&[[1, 5], [2, 5], [3, 5], [4, 5]], 2), // the two shortest
            (&[[2, 2], [3, 4], [10, 100]], 2),
        ];
        for (courses, want) in cases {
            let courses: Vec<Vec<i32>> = courses.iter().map(|c| c.to_vec()).collect();
            assert_eq!(
                Solution::schedule_course(courses.clone()),
                want,
                "{courses:?}"
            );
        }
    }

    /// Try every set: one can be taken exactly when taking it in deadline
    /// order meets every deadline.
    fn most_courses(courses: &[Vec<i32>]) -> i32 {
        let mut sorted = courses.to_vec();
        sorted.sort_by_key(|c| c[1]);
        let mut best = 0;
        for mask in 0u32..1 << sorted.len() {
            let mut day = 0;
            let fits = sorted
                .iter()
                .enumerate()
                .filter(|&(i, _)| mask >> i & 1 == 1)
                .all(|(_, c)| {
                    day += c[0];
                    day <= c[1]
                });
            if fits {
                best = best.max(mask.count_ones() as i32);
            }
        }
        best
    }

    #[test]
    fn schedule_course_matches_brute_force() {
        let mut state: u64 = 630;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let courses: Vec<Vec<i32>> = (0..1 + next(9))
                .map(|_| vec![1 + next(6) as i32, 1 + next(15) as i32])
                .collect();
            assert_eq!(
                Solution::schedule_course(courses.clone()),
                most_courses(&courses),
                "{courses:?}"
            );
        }
    }

    #[test]
    fn schedule_course_largest_input() {
        // LeetCode's 10⁴ courses: course i takes 1 day and is due on day i+1, so
        // all fit; doubling every duration halves what fits
        let n = 10_000;
        assert_eq!(
            Solution::schedule_course((0..n).map(|i| vec![1, i + 1]).collect()),
            n
        );
        assert_eq!(
            Solution::schedule_course((0..n).map(|i| vec![2, i + 1]).collect()),
            n / 2
        );
    }
}
