//! Counting: Boyer–Moore majority vote, its n/3 generalization, and
//! bucketing values by frequency. Lines marked SLOT change from problem to
//! problem.

use std::collections::HashMap;

/// The value filling more than half of `nums`. Boyer–Moore voting. 169, 1150.
pub fn majority_element(nums: &[i32]) -> i32 {
    let (mut candidate, mut count) = (0, 0);
    for &v in nums {
        if count == 0 {
            candidate = v;
        }
        count += if v == candidate { 1 } else { -1 };
    }
    candidate
}

/// Every value appearing more than n/3 times; two candidates, then a
/// confirming pass. 229.
pub fn majority_elements(nums: &[i32]) -> Vec<i32> {
    let (mut c1, mut c2, mut n1, mut n2) = (0, 1, 0, 0); // distinct starting candidates
    for &v in nums {
        if v == c1 {
            n1 += 1;
        } else if v == c2 {
            n2 += 1;
        } else if n1 == 0 {
            (c1, n1) = (v, 1);
        } else if n2 == 0 {
            (c2, n2) = (v, 1);
        } else {
            n1 -= 1;
            n2 -= 1;
        }
    }
    [c1, c2]
        .into_iter()
        .filter(|&c| nums.iter().filter(|&&v| v == c).count() > nums.len() / 3) // SLOT: the threshold
        .collect()
}

/// The `k` most frequent values in O(n) with buckets by count. 347, 451, 692.
pub fn top_k_frequent(nums: &[i32], k: usize) -> Vec<i32> {
    let mut freq: HashMap<i32, usize> = HashMap::new();
    for &v in nums {
        *freq.entry(v).or_default() += 1; // SLOT: what to count
    }
    let mut buckets = vec![Vec::new(); nums.len() + 1];
    for (v, c) in freq {
        buckets[c].push(v);
    }
    buckets.into_iter().rev().flatten().take(k).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn majority() {
        assert_eq!(majority_element(&[2, 2, 1, 1, 1, 2, 2]), 2);
        let mut got = majority_elements(&[1, 1, 1, 3, 3, 2, 2, 2]);
        got.sort_unstable();
        assert_eq!(got, [1, 2]);
        assert_eq!(majority_elements(&[3, 2, 3]), [3]);
        assert!(majority_elements(&[1, 2, 3]).is_empty());
    }

    #[test]
    fn buckets() {
        assert_eq!(top_k_frequent(&[1, 1, 1, 2, 2, 3], 2), [1, 2]);
    }
}
