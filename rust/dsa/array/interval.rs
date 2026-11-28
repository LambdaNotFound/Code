use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/*
 * Intervals => sort intervals by start time, such that intervals[i][0] < intervals[j][0]
 *
 * 1. overlap: intervals[i][1] >= intervals[j][0]
 *  i:        [a, ..., b]
 *  j:            [x, ..., y]               merge: end = max(intervals[i][1], intervals[j][1])
 *
 * 2. overlap: intervals[i][1] >= intervals[j][0] && intervals[i][1] >= intervals[j][1]
 *  i:        [a, ............, b]
 *  j:            [x, ..., y]               merge: end = max(intervals[i][1], intervals[j][1])
 *
 * 3. no overlap: intervals[i][1] < intervals[j][0]
 *  i:        [a, ..., b]
 *  j:                      [x, ..., y]
 *
 * Two intervals [a,b] and [c,d] overlap iff: a <= d AND c <= b
 *
 * The signatures are LeetCode's: intervals are Vec<Vec<i32>> pairs, where Go's
 * Meeting Rooms solutions take its own Interval struct.
 */

pub struct Solution;

impl Solution {
    /**
     * 57. Insert Interval
     *
     * intervals is sorted and non-overlapping: everything that ends before
     * new_interval goes before it, everything that starts after it goes after,
     * and whatever overlaps is absorbed into it.
     * Time: O(n), Space: O(n)
     * translated from go/dsa/array/interval.go
     */
    pub fn insert(intervals: Vec<Vec<i32>>, mut new_interval: Vec<i32>) -> Vec<Vec<i32>> {
        let mut before = Vec::new();
        let mut after = Vec::new();
        for interval in intervals {
            if interval[1] < new_interval[0] {
                before.push(interval);
            } else if new_interval[1] < interval[0] {
                after.push(interval);
            } else {
                new_interval[0] = new_interval[0].min(interval[0]);
                new_interval[1] = new_interval[1].max(interval[1]);
            }
        }
        before.push(new_interval);
        before.extend(after);
        before
    }

    /**
     * 56. Merge Intervals
     *
     * [[1,4],[2,3]] => [[1,4]]
     *
     * merge intervals template
     * Time: O(n log n), Space: O(n)
     * translated from go/dsa/array/interval.go
     */
    pub fn merge(mut intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        // step 1: sort by start time
        intervals.sort_unstable_by_key(|interval| interval[0]);

        // step 2: fold each interval into the last merged one; the empty case
        // seeds merged with the first interval, so no special start is needed
        let mut merged: Vec<Vec<i32>> = Vec::with_capacity(intervals.len());
        for interval in intervals {
            match merged.last_mut() {
                // overlap: merge
                Some(last) if interval[0] <= last[1] => last[1] = last[1].max(interval[1]),
                // no overlap: append
                _ => merged.push(interval),
            }
        }
        merged
    }

    /**
     * 435. Non-overlapping Intervals
     *
     * return the minimum number of intervals you need to remove to make
     *     the rest of the intervals non-overlapping.
     *
     * A greedy strategy works well here. After sorting intervals by their start time,
     *     we process them from left to right and always keep the interval that ends
     *     earlier when an overlap occurs.
     * Time: O(n log n), Space: O(1) beyond the sort
     * translated from go/dsa/array/interval.go
     */
    pub fn erase_overlap_intervals(mut intervals: Vec<Vec<i32>>) -> i32 {
        intervals.sort_unstable_by_key(|interval| interval[0]);
        let mut erased = 0;
        // Go tracks the kept interval's index; only its end is ever read
        let mut prev_end = intervals[0][1];
        for interval in &intervals[1..] {
            if prev_end <= interval[0] {
                prev_end = interval[1];
            } else {
                erased += 1;
                prev_end = prev_end.min(interval[1]); // keep whichever ends earlier
            }
        }
        erased
    }

    // Sort-by-end alternative: keeping the interval that ends first always
    // leaves the most room for the rest, so after sorting by end, every
    // interval that starts before the last kept end is removed.
    pub fn erase_overlap_intervals_sort_by_end_time(mut intervals: Vec<Vec<i32>>) -> i32 {
        intervals.sort_unstable_by_key(|interval| interval[1]);
        let mut erased = 0;
        let mut prev_end = i32::MIN;
        for interval in &intervals {
            if interval[0] < prev_end {
                erased += 1;
            } else {
                prev_end = interval[1];
            }
        }
        erased
    }

    /**
     * 986. Interval List Intersections
     *
     * interval intersections template, two pointers
     * Time: O(n + m), Space: O(1) beyond the output
     * translated from go/dsa/array/interval.go
     */
    pub fn interval_intersection(
        first_list: Vec<Vec<i32>>,
        second_list: Vec<Vec<i32>>,
    ) -> Vec<Vec<i32>> {
        let mut intersections = Vec::new();
        let (mut i, mut j) = (0, 0);
        while i < first_list.len() && j < second_list.len() {
            let (first, second) = (&first_list[i], &second_list[j]);
            // find overlap
            let start = first[0].max(second[0]);
            let end = first[1].min(second[1]);
            if start <= end {
                intersections.push(vec![start, end]);
            }

            // advance the pointer with the smaller end: that interval can't overlap anything later
            if first[1] < second[1] {
                i += 1;
            } else {
                j += 1;
            }
        }
        intersections
    }

    /**
     * 252. Meeting Rooms
     *
     * check if there's overlap: after sorting by start, a meeting that starts
     * before the previous one ends is a conflict
     * Time: O(n log n), Space: O(1) beyond the sort
     * translated from go/dsa/array/interval.go
     */
    pub fn can_attend_meetings(mut intervals: Vec<Vec<i32>>) -> bool {
        intervals.sort_unstable();
        intervals.windows(2).all(|pair| pair[0][1] <= pair[1][0])
    }

    /**
     * 253. Meeting Rooms II
     *
     * find the minimum number of rooms required to schedule all meetings without any conflicts.
     *
     * Two pointers: sort starts and ends separately; advance end pointer when a room frees up.
     * Time: O(n log n), Space: O(n)
     * translated from go/dsa/array/interval.go
     */
    pub fn min_meeting_rooms(intervals: Vec<Vec<i32>>) -> i32 {
        let (mut starts, mut ends): (Vec<i32>, Vec<i32>) = intervals
            .iter()
            .map(|interval| (interval[0], interval[1]))
            .unzip();
        starts.sort_unstable();
        ends.sort_unstable();

        let (mut rooms, mut end_ptr) = (0, 0);
        for start in starts {
            if start < ends[end_ptr] {
                rooms += 1;
            } else {
                end_ptr += 1; // a room frees up: reuse it
            }
        }
        rooms
    }

    // Sweep line: +1 at each start, -1 at each end, and the peak of the running
    // sum is the answer. A BTreeMap keeps the time points sorted, which replaces
    // Go's map plus a separate sort of its keys. An end and a start at the same
    // time cancel in one key, so back-to-back meetings share a room.
    pub fn min_meeting_rooms_sweep_line(intervals: Vec<Vec<i32>>) -> i32 {
        let mut timeline: BTreeMap<i32, i32> = BTreeMap::new();
        for interval in &intervals {
            *timeline.entry(interval[0]).or_default() += 1;
            *timeline.entry(interval[1]).or_default() -= 1;
        }
        timeline
            .values()
            .scan(0, |rooms, &delta| {
                *rooms += delta;
                Some(*rooms)
            })
            .max()
            .unwrap_or(0)
    }

    // Min-heap: process meetings by start time; the heap holds the end time of
    // every room in use. BinaryHeap is a max-heap, so Reverse turns it into a
    // min-heap, which replaces Go's hand-written container/heap type.
    pub fn min_meeting_rooms_min_heap(mut intervals: Vec<Vec<i32>>) -> i32 {
        intervals.sort_unstable_by_key(|interval| interval[0]);

        let mut ends: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
        for interval in &intervals {
            // earliest-ending room is free: reuse it
            if ends
                .peek()
                .is_some_and(|&Reverse(earliest)| earliest <= interval[0])
            {
                ends.pop();
            }
            // assign meeting to room (new or reused)
            ends.push(Reverse(interval[1]));
        }
        ends.len() as i32
    }

    /**
     * 1094. Car Pooling
     *
     * Each trip is a board event at `from` and an off-board event at `to`.
     * Tuples sort by position and then by delta, so at the same stop the
     * negative (off-board) delta comes first: passengers leave before new ones board.
     * Time: O(n log n), Space: O(n)
     * translated from go/dsa/array/interval.go
     */
    pub fn car_pooling(trips: Vec<Vec<i32>>, capacity: i32) -> bool {
        let mut events: Vec<(i32, i32)> = trips
            .iter()
            .flat_map(|trip| [(trip[1], trip[0]), (trip[2], -trip[0])]) // board, off-board
            .collect();
        events.sort_unstable();

        events
            .iter()
            .scan(0, |load, &(_, delta)| {
                *load += delta;
                Some(*load)
            })
            .all(|load| load <= capacity)
    }

    // Difference array alternative: the constraints bound every stop to
    // 0 <= from < to <= 1000, so index the stops directly instead of sorting
    // events. O(n + 1001) time. diff[s] is the net change at stop s and its
    // running sum is the load; drop-offs and pickups at one stop cancel inside
    // diff[s], so the "alight before board" tie-break comes for free.
    pub fn car_pooling_difference_array(trips: Vec<Vec<i32>>, capacity: i32) -> bool {
        let mut diff = [0i32; 1001];
        for trip in &trips {
            let (passengers, from, to) = (trip[0], trip[1] as usize, trip[2] as usize);
            diff[from] += passengers; // board
            diff[to] -= passengers; // off-board
        }

        diff.iter()
            .scan(0, |load, &delta| {
                *load += delta;
                Some(*load)
            })
            .all(|load| load <= capacity)
    }

    /**
     * 759. Employee Free Time
     *
     * Write a function to find the common free time for all employees from a list called schedule.
     * Each employee's schedule is represented by a list of non-overlapping intervals sorted by start times.
     * The function should return a list of finite, non-zero length intervals where all employees are free, also sorted in order.
     *
     * Input: schedule = [[[2,4],[7,10]],[[1,5]],[[6,9]]]
     * Output: [[5,6]]
     *
     * Flatten, sort by start, and walk the intervals keeping the furthest end
     * so far: any start past it opens a gap. That is merge-then-gaps in one
     * pass, and it only borrows schedule, so unlike Go nothing is modified.
     * LeetCode has no Rust template for this problem, so it takes a slice.
     * Time: O(n log n), Space: O(n)
     * translated from go/dsa/array/interval.go
     */
    pub fn employee_free_time(schedule: &[Vec<Vec<i32>>]) -> Vec<Vec<i32>> {
        let mut intervals: Vec<&Vec<i32>> = schedule.iter().flatten().collect();
        intervals.sort_unstable_by_key(|interval| interval[0]);

        let mut free = Vec::new();
        let mut prev_end = intervals[0][1];
        for interval in &intervals[1..] {
            if prev_end < interval[0] {
                // nobody is busy between prev_end and this start
                free.push(vec![prev_end, interval[0]]);
            }
            prev_end = prev_end.max(interval[1]);
        }
        free
    }

    // K-way merge alternative: each employee's list is already sorted, so a
    // min-heap holding one cursor per employee yields every interval in start
    // order without the full sort: O(n log k) time and O(k) heap space for n
    // intervals across k employees. A cursor is the tuple (start, employee,
    // index); tuples compare field by field, so no custom Ord is needed.
    pub fn employee_free_time_heap(schedule: &[Vec<Vec<i32>>]) -> Vec<Vec<i32>> {
        let mut heap: BinaryHeap<Reverse<(i32, usize, usize)>> = schedule
            .iter()
            .enumerate()
            .filter_map(|(employee, list)| {
                list.first().map(|first| Reverse((first[0], employee, 0)))
            })
            .collect();

        let mut free = Vec::new();
        // seed with the earliest start, so the first interval opens no gap
        let Some(&Reverse((mut prev_end, _, _))) = heap.peek() else {
            return free;
        };
        while let Some(Reverse((start, employee, index))) = heap.pop() {
            if prev_end < start {
                free.push(vec![prev_end, start]);
            }
            prev_end = prev_end.max(schedule[employee][index][1]);

            // advance this employee's cursor to their next interval
            if let Some(next) = schedule[employee].get(index + 1) {
                heap.push(Reverse((next[0], employee, index + 1)));
            }
        }
        free
    }

    /**
     * 1229. Meeting Scheduler
     *
     * Given the availability time slots arrays slots1 and slots2 of two people and a meeting duration,
     * return the earliest time slot that works for both of them and is of duration length.
     * If there is no common time slot that satisfies the requirements, return an empty array.
     *
     * Two-pointer sweep: at each step, compute overlap_start = max(s1, s2), overlap_end = min(e1, e2).
     * If overlap_end - overlap_start >= duration, return [overlap_start, overlap_start + duration].
     * Advance the pointer whose slot ends earlier.
     * Time: O(n log n + m log m), Space: O(1) beyond the sorts
     * translated from go/dsa/array/interval.go
     */
    pub fn min_available_duration(
        mut slots1: Vec<Vec<i32>>,
        mut slots2: Vec<Vec<i32>>,
        duration: i32,
    ) -> Vec<i32> {
        slots1.sort_unstable_by_key(|slot| slot[0]);
        slots2.sort_unstable_by_key(|slot| slot[0]);

        let (mut left, mut right) = (0, 0);
        while left < slots1.len() && right < slots2.len() {
            let overlap_start = slots1[left][0].max(slots2[right][0]);
            let overlap_end = slots1[left][1].min(slots2[right][1]);
            if overlap_end - overlap_start >= duration {
                return vec![overlap_start, overlap_start + duration];
            }

            // the slot that ends earlier cannot overlap anything the other
            // pointer hasn't reached yet, so it is safe to discard
            if slots1[left][1] < slots2[right][1] {
                left += 1;
            } else {
                right += 1;
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    type Intervals = &'static [&'static [i32]];

    fn owned(intervals: &[&[i32]]) -> Vec<Vec<i32>> {
        intervals.iter().map(|interval| interval.to_vec()).collect()
    }

    #[test]
    fn insert() {
        // same cases as Test_insert in go/dsa/array/interval_test.go, then edge cases
        let cases: &[(&str, Intervals, &[i32], Intervals)] = &[
            ("case_1", &[&[1, 3], &[6, 9]], &[2, 5], &[&[1, 5], &[6, 9]]),
            (
                "case_2",
                &[&[1, 2], &[3, 5], &[6, 7], &[8, 10], &[12, 16]],
                &[4, 8],
                &[&[1, 2], &[3, 10], &[12, 16]],
            ),
            ("empty", &[], &[5, 7], &[&[5, 7]]),
            ("after_all", &[&[1, 5]], &[6, 8], &[&[1, 5], &[6, 8]]),
            ("before_all", &[&[3, 5]], &[1, 2], &[&[1, 2], &[3, 5]]),
            ("inside_one", &[&[1, 5]], &[2, 3], &[&[1, 5]]),
            ("covers_all", &[&[1, 2], &[3, 4]], &[0, 10], &[&[0, 10]]),
        ];
        for &(name, intervals, new_interval, want) in cases {
            assert_eq!(
                Solution::insert(owned(intervals), new_interval.to_vec()),
                owned(want),
                "case {name}"
            );
        }
    }

    #[test]
    fn merge() {
        // same cases as Test_merge in go/dsa/array/interval_test.go
        let cases: &[(&str, Intervals, Intervals)] = &[
            (
                "leetcode_example1",
                &[&[1, 3], &[2, 6], &[8, 10], &[15, 18]],
                &[&[1, 6], &[8, 10], &[15, 18]],
            ),
            ("leetcode_example2", &[&[1, 4], &[4, 5]], &[&[1, 5]]),
            (
                "no_overlap",
                &[&[1, 2], &[3, 4], &[5, 6]],
                &[&[1, 2], &[3, 4], &[5, 6]],
            ),
            ("all_merge", &[&[1, 10], &[2, 3], &[4, 8]], &[&[1, 10]]),
            ("single_interval", &[&[1, 5]], &[&[1, 5]]),
            ("unordered_input", &[&[4, 5], &[1, 3], &[2, 4]], &[&[1, 5]]),
        ];
        for &(name, intervals, want) in cases {
            assert_eq!(
                Solution::merge(owned(intervals)),
                owned(want),
                "case {name}"
            );
        }
    }

    #[test]
    fn erase_overlap_intervals() {
        // same cases as Test_eraseOverlapIntervals in go/dsa/array/interval_test.go
        let cases: &[(&str, Intervals, i32)] = &[
            ("leetcode_1", &[&[1, 2], &[2, 3], &[3, 4], &[1, 3]], 1),
            ("leetcode_2", &[&[1, 2], &[1, 2], &[1, 2]], 2),
            ("leetcode_3", &[&[1, 2], &[2, 3]], 0),
            ("single", &[&[1, 5]], 0),
            ("no_overlap", &[&[1, 2], &[3, 4], &[5, 6]], 0),
            ("all_overlap", &[&[1, 10], &[2, 5], &[3, 4]], 2),
        ];
        for &(name, intervals, want) in cases {
            assert_eq!(
                Solution::erase_overlap_intervals(owned(intervals)),
                want,
                "sort_by_start case {name}"
            );
            assert_eq!(
                Solution::erase_overlap_intervals_sort_by_end_time(owned(intervals)),
                want,
                "sort_by_end case {name}"
            );
        }
    }

    #[test]
    fn interval_intersection() {
        // same cases as Test_intervalIntersection in go/dsa/array/interval_test.go
        let cases: &[(&str, Intervals, Intervals, Intervals)] = &[
            (
                "leetcode_example",
                &[&[0, 2], &[5, 10], &[13, 23], &[24, 25]],
                &[&[1, 5], &[8, 12], &[15, 24], &[25, 26]],
                &[&[1, 2], &[5, 5], &[8, 10], &[15, 23], &[24, 24], &[25, 25]],
            ),
            (
                "no_intersection",
                &[&[1, 2], &[5, 6]],
                &[&[3, 4], &[7, 8]],
                &[],
            ),
            ("one_list_empty", &[&[1, 5]], &[], &[]),
            (
                "full_overlap",
                &[&[1, 10]],
                &[&[2, 4], &[6, 8]],
                &[&[2, 4], &[6, 8]],
            ),
            ("exact_touch", &[&[1, 3]], &[&[3, 5]], &[&[3, 3]]),
        ];
        for &(name, first, second, want) in cases {
            assert_eq!(
                Solution::interval_intersection(owned(first), owned(second)),
                owned(want),
                "case {name}"
            );
        }
    }

    #[test]
    fn can_attend_meetings() {
        // same cases as Test_canAttendMeetings in go/dsa/array/interval_test.go,
        // then unsorted input whose overlap shows only after sorting
        let cases: &[(&str, Intervals, bool)] = &[
            ("can_attend", &[&[0, 30], &[35, 50], &[55, 60]], true),
            ("overlap", &[&[0, 30], &[5, 10]], false),
            ("adjacent", &[&[0, 10], &[10, 20]], true),
            ("single", &[&[5, 10]], true),
            ("exact_overlap", &[&[1, 5], &[1, 5]], false),
            ("empty", &[], true),
            ("unsorted_overlap", &[&[15, 20], &[0, 30]], false),
        ];
        for &(name, intervals, want) in cases {
            assert_eq!(
                Solution::can_attend_meetings(owned(intervals)),
                want,
                "case {name}"
            );
        }
    }

    #[test]
    fn min_meeting_rooms() {
        // same cases as Test_minMeetingRooms in go/dsa/array/interval_test.go,
        // then LeetCode example 2 and no meetings
        let cases: &[(&str, Intervals, i32)] = &[
            ("leetcode_1", &[&[0, 30], &[5, 10], &[15, 20]], 2),
            ("no_overlap", &[&[0, 10], &[10, 20]], 1),
            ("all_overlap", &[&[0, 10], &[1, 9], &[2, 8]], 3),
            ("single", &[&[5, 10]], 1),
            ("two_rooms", &[&[0, 5], &[0, 5]], 2),
            ("leetcode_2", &[&[7, 10], &[2, 4]], 1),
            ("empty", &[], 0),
        ];
        type MinRooms = fn(Vec<Vec<i32>>) -> i32;
        let solutions: [(&str, MinRooms); 3] = [
            ("two_pointer", Solution::min_meeting_rooms),
            ("sweep_line", Solution::min_meeting_rooms_sweep_line),
            ("min_heap", Solution::min_meeting_rooms_min_heap),
        ];
        for &(name, intervals, want) in cases {
            for (solution, solve) in solutions {
                assert_eq!(solve(owned(intervals)), want, "{solution} case {name}");
            }
        }
    }

    #[test]
    fn car_pooling() {
        // same cases as Test_carPooling in go/dsa/array/interval_test.go,
        // then LeetCode example 2 and the far end of the stop range
        let cases: &[(&str, Intervals, i32, bool)] = &[
            ("single_trip_at_capacity", &[&[3, 1, 5]], 3, true),
            (
                "two_trips_exceed_capacity",
                &[&[3, 1, 5], &[3, 3, 7]],
                4,
                false,
            ),
            (
                "alight_before_board_same_stop",
                &[&[2, 1, 5], &[3, 5, 7]],
                3,
                true,
            ),
            (
                "multiple_trips_within_capacity",
                &[&[2, 1, 5], &[3, 3, 7]],
                4,
                false,
            ),
            ("one_passenger_large_capacity", &[&[1, 0, 100]], 100, true),
            ("leetcode_2", &[&[2, 1, 5], &[3, 3, 7]], 5, true),
            ("last_stop", &[&[5, 999, 1000]], 4, false),
        ];
        for &(name, trips, capacity, want) in cases {
            assert_eq!(
                Solution::car_pooling(owned(trips), capacity),
                want,
                "event_sort case {name}"
            );
            assert_eq!(
                Solution::car_pooling_difference_array(owned(trips), capacity),
                want,
                "difference_array case {name}"
            );
        }
    }

    #[test]
    fn employee_free_time() {
        // same cases as Test_employeeFreeTime in go/dsa/array/interval_test.go,
        // then the docstring example and touching intervals
        let cases: &[(&str, &[Intervals], Intervals)] = &[
            (
                "leetcode_1",
                &[&[&[1, 3], &[6, 7]], &[&[2, 4]], &[&[2, 5], &[9, 12]]],
                &[&[5, 6], &[7, 9]],
            ),
            ("single_gap", &[&[&[1, 3]], &[&[5, 7]]], &[&[3, 5]]),
            ("no_gap", &[&[&[1, 5]], &[&[2, 4]]], &[]),
            (
                "three_gaps",
                &[&[&[1, 2]], &[&[4, 5]], &[&[7, 8]]],
                &[&[2, 4], &[5, 7]],
            ),
            (
                "docstring_example",
                &[&[&[2, 4], &[7, 10]], &[&[1, 5]], &[&[6, 9]]],
                &[&[5, 6]],
            ),
            ("touching", &[&[&[1, 3]], &[&[3, 5]]], &[]),
        ];
        for &(name, schedule, want) in cases {
            let schedule: Vec<Vec<Vec<i32>>> = schedule.iter().map(|e| owned(e)).collect();
            assert_eq!(
                Solution::employee_free_time(&schedule),
                owned(want),
                "flatten_sort case {name}"
            );
            assert_eq!(
                Solution::employee_free_time_heap(&schedule),
                owned(want),
                "k_way_heap case {name}"
            );
        }
        assert!(Solution::employee_free_time_heap(&[]).is_empty());
    }

    #[test]
    fn min_available_duration() {
        // same cases as Test_minAvailableDuration in go/dsa/array/interval_test.go
        let slots1: Intervals = &[&[10, 50], &[60, 120], &[140, 210]];
        let slots2: Intervals = &[&[0, 15], &[60, 70]];
        let cases: &[(&str, Intervals, Intervals, i32, &[i32])] = &[
            ("leetcode_example1", slots1, slots2, 8, &[60, 68]),
            ("leetcode_example2", slots1, slots2, 12, &[]),
            (
                "overlap_exactly_duration",
                &[&[10, 20]],
                &[&[15, 30]],
                5,
                &[15, 20],
            ),
            (
                "unsorted_input",
                &[&[140, 210], &[10, 50], &[60, 120]],
                &[&[60, 70], &[0, 15]],
                8,
                &[60, 68],
            ),
            (
                "earliest_slot_wins",
                &[&[0, 100]],
                &[&[50, 60], &[10, 30]],
                5,
                &[10, 15],
            ),
            ("touching_slots", &[&[0, 10]], &[&[10, 20]], 1, &[]),
        ];
        for &(name, slots1, slots2, duration, want) in cases {
            assert_eq!(
                Solution::min_available_duration(owned(slots1), owned(slots2), duration),
                want,
                "case {name}"
            );
        }
    }
}
