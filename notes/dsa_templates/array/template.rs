//! Array templates: interval merge, interval intersection, sweep line for
//! peak overlap, cyclic sort, and rotation by reversal.
//! Lines marked SLOT change from problem to problem.

/// Merges overlapping `[start, end]` intervals. 56, 57; 435 counts drops.
pub fn merge(mut intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    intervals.sort_unstable_by_key(|iv| iv[0]);
    let mut merged: Vec<Vec<i32>> = Vec::with_capacity(intervals.len());
    for iv in intervals {
        match merged.last_mut() {
            // SLOT: overlap test (< if touching ends stay apart)
            Some(last) if iv[0] <= last[1] => last[1] = last[1].max(iv[1]),
            _ => merged.push(iv),
        }
    }
    merged
}

/// Intersections of two sorted lists of disjoint closed intervals.
/// The overlap is `[max(starts), min(ends)]`; advance whichever ends first.
/// 986, 1229.
pub fn intersect(a: &[Vec<i32>], b: &[Vec<i32>]) -> Vec<Vec<i32>> {
    let (mut i, mut j) = (0, 0);
    let mut res = Vec::new();
    while i < a.len() && j < b.len() {
        let (lo, hi) = (a[i][0].max(b[j][0]), a[i][1].min(b[j][1]));
        if lo <= hi {
            // SLOT: what to do with an overlap
            res.push(vec![lo, hi]);
        }
        if a[i][1] < b[j][1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    res
}

/// Most half-open `[start, end)` intervals open at once. Tuples sort
/// lexicographically, so `(t, -1)` comes before `(t, 1)`: an interval ending
/// at `t` frees its slot for one starting at `t`. 253, 1094, 759.
pub fn max_overlap(intervals: &[Vec<i32>]) -> i32 {
    let mut events: Vec<(i32, i32)> = intervals
        .iter()
        .flat_map(|iv| [(iv[0], 1), (iv[1], -1)]) // SLOT: the deltas
        .collect();
    events.sort_unstable();
    events
        .iter()
        .scan(0, |open, &(_, delta)| {
            *open += delta;
            Some(*open)
        })
        .max()
        .unwrap_or(0)
}

/// Smallest positive int absent from `nums`, O(n) time and O(1) space.
/// Cyclic sort: put each `v` in `[1, n]` at index `v - 1`, then scan. 41.
pub fn first_missing_positive(nums: &mut [i32]) -> i32 {
    let n = nums.len() as i32;
    for i in 0..nums.len() {
        // SLOT: which values have a home
        while (1..=n).contains(&nums[i]) && nums[(nums[i] - 1) as usize] != nums[i] {
            let home = (nums[i] - 1) as usize;
            nums.swap(i, home);
        }
    }
    (1..=n)
        .find(|&want| nums[(want - 1) as usize] != want)
        .unwrap_or(n + 1)
}

/// Rotates right by `k` in place with three reversals. 189, 151.
/// `nums.rotate_right(k)` is the std one-liner; this is the pattern behind it.
pub fn rotate(nums: &mut [i32], k: usize) {
    if nums.is_empty() {
        return;
    }
    let k = k % nums.len();
    nums.reverse();
    nums[..k].reverse();
    nums[k..].reverse();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_joins_overlaps() {
        let got = merge(vec![vec![8, 10], vec![1, 3], vec![2, 6], vec![15, 18]]);
        assert_eq!(got, vec![vec![1, 6], vec![8, 10], vec![15, 18]]);
    }

    #[test]
    fn intersect_two_lists() {
        let a = [vec![0, 2], vec![5, 10], vec![13, 23], vec![24, 25]];
        let b = [vec![1, 5], vec![8, 12], vec![15, 24], vec![25, 26]];
        let want = [[1, 2], [5, 5], [8, 10], [15, 23], [24, 24], [25, 25]];
        assert_eq!(intersect(&a, &b), want.map(Vec::from).to_vec());
    }

    #[test]
    fn max_overlap_frees_on_tie() {
        assert_eq!(max_overlap(&[vec![0, 30], vec![5, 10], vec![15, 20]]), 2);
        assert_eq!(max_overlap(&[vec![1, 5], vec![5, 10]]), 1);
        assert_eq!(max_overlap(&[]), 0);
    }

    #[test]
    fn first_missing_positive_cyclic_sort() {
        assert_eq!(first_missing_positive(&mut [3, 4, -1, 1]), 2);
        assert_eq!(first_missing_positive(&mut [1, 2, 0]), 3);
        assert_eq!(first_missing_positive(&mut [1, 1]), 2);
    }

    #[test]
    fn rotate_by_reversal() {
        let mut nums = [1, 2, 3, 4, 5, 6, 7];
        rotate(&mut nums, 3);
        assert_eq!(nums, [5, 6, 7, 1, 2, 3, 4]);
    }
}
