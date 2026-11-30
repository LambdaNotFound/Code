//! `partition_point(|&x| x <= target)` returns the first index whose value is
//! greater than `target`:
//!
//! - the length when no value is greater
//! - 0 when every value is greater

/// Detection towers stand at various locations along a border, and every
/// sensor detects up to the same fixed range. Given the positions of the
/// towers and the border crossings, return the minimum range that covers every
/// crossing.
///
/// ```text
/// 1 2 3 4 6 10 12 - Border Crossings
/// 1     4 6       - Towers
/// Output: 6
/// ```
///
/// This is the same problem as 475 below, with towers as the heaters and
/// crossings as the houses.
///
/// translated from go/dsa/binary_search/sensor_coverage.go
pub fn min_sensor_range(crossings: &[i32], towers: &[i32]) -> i32 {
    Solution::find_radius(crossings.to_vec(), towers.to_vec())
}

pub struct Solution;

impl Solution {
    /**
     * 475. Heaters
     *
     * Each house needs its nearest heater, and the radius must cover the house
     * that is farthest from its own. split_at gives the heaters on each side
     * of the house. last() and first() then return an Option, so a missing
     * neighbor needs no sentinel.
     *
     * Time: O((H + N) log N) for H houses and N heaters, including the sort
     * Space: O(log N), the sort's stack
     *
     * [1,  3, 7, 10]
     *      3, 7
     *  |<2>|  |<3>|
     *
     * translated from go/dsa/binary_search/sensor_coverage.go
     */
    pub fn find_radius(houses: Vec<i32>, mut heaters: Vec<i32>) -> i32 {
        heaters.sort_unstable();

        let nearest = |house: i32| {
            let (left, right) = heaters.split_at(heaters.partition_point(|&h| h <= house));
            let to_left = left.last().map(|heater| house - heater);
            let to_right = right.first().map(|heater| heater - house);
            to_left.into_iter().chain(to_right).min()
        };
        houses.into_iter().filter_map(nearest).max().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::{Solution, min_sensor_range};

    #[test]
    fn find_radius() {
        let cases: &[(&[i32], &[i32], i32)] = &[
            // same cases as Test_findRadius in
            // go/dsa/binary_search/sensor_coverage_test.go
            (&[1, 2, 3], &[2], 1),
            (&[1, 2, 3, 4], &[1, 4], 1),
            (&[5], &[5], 0),
            (&[1], &[10], 9),
            (&[3, 7, 10], &[1], 9),
            (&[1, 4, 8], &[10], 9),
            (&[4, 1, 3], &[7, 2], 2), // unsorted
            (&[1, 5], &[2], 3),
        ];
        for &(houses, heaters, want) in cases {
            let got = Solution::find_radius(houses.to_vec(), heaters.to_vec());
            assert_eq!(got, want, "{houses:?}, {heaters:?}");
        }
    }

    #[test]
    fn sensor_range() {
        let cases: &[(&[i32], &[i32], i32)] = &[
            // same cases as Test_minSensorRange in
            // go/dsa/binary_search/sensor_coverage_test.go
            (&[1, 2, 3, 4, 6, 10, 12], &[1, 4, 6], 6),
            (&[1, 2, 3, 4, 5], &[3], 2),
            (&[1, 3, 5, 7], &[2, 6], 1),
            (&[5], &[5], 0),
            (&[1, 10], &[5], 5),
            (&[1, 5, 10], &[1, 10], 4),
            (&[10], &[1], 9),
            (&[12, 1, 6, 4, 10, 2, 3], &[6, 1, 4], 6),
            (&[1, 4, 6], &[1, 4, 6], 0),
            (&[7], &[3], 4),
        ];
        for &(crossings, towers, want) in cases {
            let got = min_sensor_range(crossings, towers);
            assert_eq!(got, want, "{crossings:?}, {towers:?}");
        }
    }
}
