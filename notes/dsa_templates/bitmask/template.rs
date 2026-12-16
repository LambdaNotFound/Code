//! Bitmask DP: subsets as integers. DP over subsets ending at a node
//! (traveling salesman), DP over subsets that fill groups, and enumerating
//! the submasks of a mask. They fit when n is at most about 20.
//! Lines marked SLOT change from problem to problem.

/// Shortest route from city 0 through every city and back. `dp[mask][last]`
/// is the cheapest visit of exactly `mask`, ending at `last`. O(2^n · n²).
/// 943, 1125, 847.
pub fn shortest_tour(dist: &[Vec<u32>]) -> u32 {
    let n = dist.len();
    let full = (1usize << n) - 1;
    let mut dp = vec![vec![u32::MAX; n]; 1 << n];
    dp[1][0] = 0; // SLOT: start states
    for mask in 1..=full {
        for last in 0..n {
            let cost = dp[mask][last];
            if mask & (1 << last) == 0 || cost == u32::MAX {
                continue;
            }
            for next in (0..n).filter(|&next| mask & (1 << next) == 0) {
                let nm = mask | (1 << next);
                dp[nm][next] = dp[nm][next].min(cost + dist[last][next]); // SLOT: transition cost
            }
        }
    }
    (0..n)
        .filter(|&last| dp[full][last] != u32::MAX)
        .map(|last| dp[full][last] + dist[last][0]) // SLOT: close the tour
        .min()
        .unwrap_or(0)
}

/// Whether `nums` splits into `k` equal-sum groups. `dp[mask]` is the fill
/// of the current group after using `mask`, or `None`. O(2^n · n). 698, 473.
pub fn can_partition_k_subsets(nums: &[i32], k: i32) -> bool {
    let total: i32 = nums.iter().sum();
    if total % k != 0 {
        return false;
    }
    let target = total / k;
    let n = nums.len();
    let mut dp: Vec<Option<i32>> = vec![None; 1 << n];
    dp[0] = Some(0);
    for mask in 0..1usize << n {
        let Some(fill) = dp[mask] else { continue };
        for (i, &v) in nums.iter().enumerate() {
            let next = mask | (1 << i);
            if mask & (1 << i) == 0 && dp[next].is_none() && fill + v <= target {
                // SLOT: may i join the current group?
                dp[next] = Some((fill + v) % target); // a full group wraps to 0
            }
        }
    }
    dp[(1 << n) - 1] == Some(0)
}

/// Every non-empty submask of `mask`, largest first; O(3^n) over all masks.
/// `successors` turns the `(sub - 1) & mask` step into an iterator.
pub fn submasks(mask: u32) -> impl Iterator<Item = u32> {
    std::iter::successors((mask != 0).then_some(mask), move |&sub| {
        let next = (sub - 1) & mask;
        (next != 0).then_some(next)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tsp() {
        let dist = [
            vec![0, 10, 15, 20],
            vec![10, 0, 35, 25],
            vec![15, 35, 0, 30],
            vec![20, 25, 30, 0],
        ];
        assert_eq!(shortest_tour(&dist), 80);
    }

    #[test]
    fn k_groups() {
        assert!(can_partition_k_subsets(&[4, 3, 2, 3, 5, 2, 1], 4));
        assert!(!can_partition_k_subsets(&[1, 2, 3, 4], 3));
    }

    #[test]
    fn submask_order() {
        let got: Vec<u32> = submasks(0b1011).collect();
        assert_eq!(
            got,
            [0b1011, 0b1010, 0b1001, 0b1000, 0b0011, 0b0010, 0b0001]
        );
        assert_eq!(submasks(0).count(), 0);
    }
}
