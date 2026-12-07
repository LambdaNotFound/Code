//! Quick sort on a slice and on a linked list (148. Sort List)

use std::cmp::Ordering;

use crate::types::ListNode;

/**
 * Quick sort on a slice; not a LeetCode problem
 *
 *               partition(start, end)
 *               /          |         \
 * [less than pivot... ], pivot, [greater than pivot... ]
 *
 * Lomuto partition: j walks the range while i marks the end of the block
 * smaller than the pivot; the pivot is then swapped in at i.
 *
 * A Rust slice carries its own range, so this takes the slice where Go takes
 * start and end, and split_at_mut hands out the two sides as separate slices.
 * Go recurses into both sides, one call per element on sorted input. Here the
 * smaller side recurses and the loop carries on with the larger, so the
 * recursion is at most log n deep on any input.
 *
 * Time: O(n log n) on average, O(n²) worst case, as on sorted input with the
 * last element as pivot
 * Space: O(log n) for the recursion
 * translated from go/dsa/divide_and_conquer/quick_sort.go (quickSort)
 */
pub fn quick_sort(mut arr: &mut [i32]) {
    while arr.len() > 1 {
        let pivot = partition_last(arr);
        let (left, right) = std::mem::take(&mut arr).split_at_mut(pivot);
        let right = &mut right[1..]; // the pivot is already in place
        if left.len() < right.len() {
            quick_sort(left);
            arr = right;
        } else {
            quick_sort(right);
            arr = left;
        }
    }
}

// The partitions take the range as a subslice, where Go takes low and high,
// and return the pivot's index within it: Go's
// partitionLast(arr, low, high) is partition_last(&mut arr[low..=high]) + low.

/// Partitions arr around its last element, smaller values first, and returns
/// the pivot's final index.
pub fn partition_last(arr: &mut [i32]) -> usize {
    let high = arr.len() - 1;
    let mut i = 0; // arr[..i] < pivot
    for j in 0..high {
        if arr[j] < arr[high] {
            // `<=` works too, putting equal values first
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(i, high);
    i
}

/// partition_last with larger values first, for a descending sort.
pub fn partition_last_desc(arr: &mut [i32]) -> usize {
    let high = arr.len() - 1;
    let mut i = 0; // arr[..i] > pivot
    for j in 0..high {
        if arr[j] > arr[high] {
            // `>=` works too
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(i, high);
    i
}

/// Partitions arr around its first element, values no larger than it first,
/// and returns the pivot's final index.
pub fn partition_first(arr: &mut [i32]) -> usize {
    let mut i = 1; // arr[1..i] <= pivot
    for j in 1..arr.len() {
        if arr[j] <= arr[0] {
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(0, i - 1);
    i - 1
}

/// partition_first with larger values first, for a descending sort.
pub fn partition_first_desc(arr: &mut [i32]) -> usize {
    let mut i = 1; // arr[1..i] > pivot
    for j in 1..arr.len() {
        if arr[j] > arr[0] {
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(0, i - 1);
    i - 1
}

pub struct Solution;

impl Solution {
    /**
     * Quick sort on a linked list
     *
     * 148. Sort List
     *
     * The head node is the pivot. Move every node into one of three lists, less
     * than, equal to and greater than the pivot; the equal list keeps a run of
     * equal values from being split one node at a time. Order within a list
     * does not matter yet, so each node is pushed on its list's front, which
     * needs no tail pointer.
     *
     * Go sorts the outer two lists recursively and joins all three, one call
     * per node on a sorted list. Here a stack holds the lists still to sort and
     * the sorted runs between them: pushing greater, then equal, then less pops
     * less first, and everything less produces comes off before equal, so the
     * runs leave the stack in sorted order and go on the end of the result.
     *
     * Time: O(n log n) on average; O(n²) on a sorted list, where the head pivot
     * splits off one node per pass
     * Space: O(log n) for the stack on average, O(n) on a sorted list
     * translated from go/dsa/divide_and_conquer/quick_sort.go
     */
    pub fn sort_list_quick_sort(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut result = None;
        let mut tail = &mut result; // the empty link at the end of the result
        let mut stack = vec![(head, false)]; // (list, already sorted)
        while let Some((list, sorted)) = stack.pop() {
            let Some(first) = list else { continue };
            if sorted || first.next.is_none() {
                *tail = Some(first);
                while tail.is_some() {
                    tail = &mut tail.as_mut().expect("checked is_some").next;
                }
                continue;
            }

            let pivot = first.val;
            let (mut less, mut equal, mut greater) = (None, None, None);
            let mut rest = Some(first);
            while let Some(mut node) = rest {
                rest = node.next.take();
                let side = match node.val.cmp(&pivot) {
                    Ordering::Less => &mut less,
                    Ordering::Equal => &mut equal,
                    Ordering::Greater => &mut greater,
                };
                node.next = side.take();
                *side = Some(node);
            }
            stack.push((greater, false));
            stack.push((equal, true));
            stack.push((less, false));
        }
        result
    }

    // sort_list_swap_values: quick sort that leaves every node where it is and
    // swaps values instead, with the first value of each range as the pivot.
    // Go walks two pointers along the list, the last node holding a smaller
    // value and the current one. A Box list lends out one mutable path at a
    // time, so this first collects a &mut to every node's value, which the
    // borrow checker accepts because no two of them overlap, then quick sorts
    // through them. Equal values all land on one side, so a run of them costs
    // O(n²), as does a sorted list.
    // Time: O(n log n) on average, O(n²) on a sorted list or a run of equal values
    // Space: O(n) for the references, O(log n) for the recursion
    pub fn sort_list_swap_values(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut vals: Vec<&mut i32> = Vec::new();
        let mut cur = head.as_deref_mut();
        while let Some(node) = cur {
            vals.push(&mut node.val);
            cur = node.next.as_deref_mut();
        }
        Self::quick_sort_values(&mut vals);
        head
    }

    /// Quick sorts the values behind the references, first value as pivot; the
    /// smaller side recurses and the loop carries on with the larger.
    fn quick_sort_values(mut vals: &mut [&mut i32]) {
        while vals.len() > 1 {
            let pivot = *vals[0];
            let mut last = 0; // vals[1..=last] hold values smaller than pivot
            for cur in 1..vals.len() {
                if *vals[cur] < pivot {
                    last += 1;
                    Self::swap_values(vals, last, cur);
                }
            }
            Self::swap_values(vals, 0, last);

            let (left, right) = std::mem::take(&mut vals).split_at_mut(last);
            let right = &mut right[1..];
            if left.len() < right.len() {
                Self::quick_sort_values(left);
                vals = right;
            } else {
                Self::quick_sort_values(right);
                vals = left;
            }
        }
    }

    /// Swaps the values two references point at; the references stay put.
    /// Two `&mut` taken from one slice at once must come from split_at_mut.
    fn swap_values(vals: &mut [&mut i32], i: usize, j: usize) {
        let (lo, hi) = (i.min(j), i.max(j));
        if lo < hi {
            let (front, back) = vals.split_at_mut(hi);
            std::mem::swap(&mut *front[lo], &mut *back[0]);
        }
    }
}

/**
 * Tests: Go's cases from go/dsa/divide_and_conquer/quick_sort_test.go, random
 * checks against sorting, and long sorted input. The 148 list sorts are
 * tested with merge sort's, in merge_sort.rs.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Partition = fn(&mut [i32]) -> usize;

    /// A deterministic stream of numbers below n, so failures reproduce.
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
    fn quick_sort_cases() {
        // same cases as Test_quickSort in go/dsa/divide_and_conquer/quick_sort_test.go
        let cases: [(&[i32], &[i32]); 9] = [
            (&[5, 6, 7, 2, 1, 0], &[0, 1, 2, 5, 6, 7]),
            (&[1, 2, 3, 4, 5], &[1, 2, 3, 4, 5]),
            (&[5, 4, 3, 2, 1], &[1, 2, 3, 4, 5]),
            (&[], &[]),
            (&[42], &[42]),
            (&[3, 1], &[1, 3]),
            (&[3, 1, 2, 1, 3], &[1, 1, 2, 3, 3]),
            (&[7, 7, 7, 7], &[7, 7, 7, 7]),
            (&[-3, -1, -7, 2, 0], &[-7, -3, -1, 0, 2]),
        ];
        for (input, want) in cases {
            let mut arr = input.to_vec();
            quick_sort(&mut arr);
            assert_eq!(arr, want, "{input:?}");
        }
    }

    #[test]
    fn quick_sort_matches_sorting() {
        let mut next = lcg(16);
        for _ in 0..200 {
            let mut arr: Vec<i32> = (0..next(41)).map(|_| next(11) as i32 - 5).collect();
            let mut want = arr.clone();
            want.sort_unstable();
            quick_sort(&mut arr);
            assert_eq!(arr, want);
        }
    }

    #[test]
    fn quick_sort_long_sorted_input() {
        // sorted input splits off one element per pass, which Go's recursion
        // would nest 5,000 deep; here the recursion takes only the smaller side
        let mut arr: Vec<i32> = (0..5_000).collect();
        quick_sort(&mut arr);
        assert!(arr.is_sorted());
        let mut arr: Vec<i32> = (0..5_000).rev().collect();
        quick_sort(&mut arr);
        assert!(arr.is_sorted());
    }

    #[test]
    fn partitions() {
        // same cases as Test_partitionLast, Test_partitionLastDesc,
        // Test_partitionFirst and Test_partitionFirstDesc in
        // go/dsa/divide_and_conquer/quick_sort_test.go, as
        // (input, low, high, want index, want array)
        type Case = (&'static [i32], usize, usize, usize, &'static [i32]);
        let cases: [(&str, Partition, Case); 15] = [
            (
                "last",
                partition_last,
                (&[7, 3, 4, 6, 5, 5], 0, 5, 2, &[3, 4, 5, 6, 5, 7]),
            ),
            (
                "last",
                partition_last,
                (&[3, 7, 5, 9, 3], 0, 4, 0, &[3, 7, 5, 9, 3]),
            ), // nothing < 3
            ("last", partition_last, (&[5, 2], 0, 1, 0, &[2, 5])),
            (
                "last",
                partition_last,
                (&[0, 5, 3, 1, 0], 1, 4, 1, &[0, 0, 3, 1, 5]),
            ), // a subrange
            (
                "last_desc",
                partition_last_desc,
                (&[7, 3, 4, 6, 5, 5], 0, 5, 2, &[7, 6, 5, 3, 5, 4]),
            ),
            (
                "last_desc",
                partition_last_desc,
                (&[2, 5], 0, 1, 0, &[5, 2]),
            ),
            (
                "last_desc",
                partition_last_desc,
                (&[3, 1, 2, 9], 0, 3, 0, &[9, 1, 2, 3]),
            ),
            (
                "first",
                partition_first,
                (&[7, 3, 4, 6, 5, 5], 0, 5, 5, &[5, 3, 4, 6, 5, 7]),
            ),
            (
                "first",
                partition_first,
                (&[1, 4, 3, 2], 0, 3, 0, &[1, 4, 3, 2]),
            ), // pivot smallest
            ("first", partition_first, (&[3, 1], 0, 1, 1, &[1, 3])),
            (
                "first",
                partition_first,
                (&[5, 1, 2, 3, 4], 0, 4, 4, &[4, 1, 2, 3, 5]),
            ), // all smaller
            (
                "first_desc",
                partition_first_desc,
                (&[7, 3, 4, 6, 5, 5], 0, 5, 0, &[7, 3, 4, 6, 5, 5]),
            ),
            (
                "first_desc",
                partition_first_desc,
                (&[1, 4, 3, 2], 0, 3, 3, &[2, 4, 3, 1]),
            ),
            (
                "first_desc",
                partition_first_desc,
                (&[1, 3], 0, 1, 1, &[3, 1]),
            ),
            (
                "first_desc",
                partition_first_desc,
                (&[5, 4, 3, 2, 1], 0, 4, 0, &[5, 4, 3, 2, 1]),
            ),
        ];
        for (name, partition, (input, low, high, want_index, want_arr)) in cases {
            let mut arr = input.to_vec();
            assert_eq!(
                partition(&mut arr[low..=high]) + low,
                want_index,
                "{name}: {input:?}"
            );
            assert_eq!(arr, want_arr, "{name}: {input:?}");
        }
    }

    #[test]
    fn partitions_on_random_ranges() {
        // which end the pivot comes from, and what holds for every value before it
        type GoesBefore = fn(i32, i32) -> bool;
        let partitions: [(&str, Partition, bool, GoesBefore); 4] = [
            ("last", partition_last, false, |v, p| v < p),
            ("last_desc", partition_last_desc, false, |v, p| v > p),
            ("first", partition_first, true, |v, p| v <= p),
            ("first_desc", partition_first_desc, true, |v, p| v > p),
        ];
        let mut next = lcg(24);
        for _ in 0..300 {
            let before: Vec<i32> = (0..1 + next(20)).map(|_| next(7) as i32).collect();
            let low = next(before.len() as u64) as usize;
            let high = low + next((before.len() - low) as u64) as usize;
            for (name, partition, pivot_first, goes_before) in partitions {
                let pivot = before[if pivot_first { low } else { high }];
                let mut arr = before.clone();
                let got = partition(&mut arr[low..=high]) + low;

                assert_eq!(arr[got], pivot, "{name}: the pivot at the returned index");
                for i in (low..=high).filter(|&i| i != got) {
                    assert_eq!(
                        i < got,
                        goes_before(arr[i], pivot),
                        "{name}: {arr:?} around {got}"
                    );
                }
                assert_eq!(arr[..low], before[..low], "{name}");
                assert_eq!(arr[high + 1..], before[high + 1..], "{name}");
            }
        }
    }
}
