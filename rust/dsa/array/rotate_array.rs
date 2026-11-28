pub struct Solution;

impl Solution {
    /**
     * 189. Rotate Array
     *
     * [1,2,3,4,5,6,7], k = 3 => [5,6,7,1,2,3,4]
     *
     * reverse subarray + full reverse
     * [0:n-k] [n-k,n]
     * 4,3,2,1, 7,6,5
     * Time: O(n), Space: O(1)
     * translated from go/dsa/array/rotate_array.go
     */
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn rotate(nums: &mut Vec<i32>, k: i32) {
        let n = nums.len();
        let k = k as usize % n;
        nums[..n - k].reverse();
        nums[n - k..].reverse();
        nums.reverse();
    }

    // Standard library alternative: slice::rotate_right does the same rotation
    // in place, O(n) time and O(1) space. It is what Rust code would call; the
    // three reversals above are the version to explain in an interview.
    #[allow(clippy::ptr_arg)] // LeetCode's signature
    pub fn rotate_builtin(nums: &mut Vec<i32>, k: i32) {
        let k = k as usize % nums.len();
        nums.rotate_right(k);
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn rotate() {
        // same cases as Test_rotateArray in go/dsa/array/rotate_array_test.go
        let cases: &[(&str, &[i32], i32, &[i32])] = &[
            (
                "leetcode_example1",
                &[1, 2, 3, 4, 5, 6, 7],
                3,
                &[5, 6, 7, 1, 2, 3, 4],
            ),
            (
                "leetcode_example2",
                &[-1, -100, 3, 99],
                2,
                &[3, 99, -1, -100],
            ),
            ("k_zero", &[1, 2, 3], 0, &[1, 2, 3]),
            ("k_equals_len", &[1, 2, 3], 3, &[1, 2, 3]),
            ("k_greater_than_len", &[1, 2, 3], 5, &[2, 3, 1]), // 5 % 3 = 2 right-rotations
            ("single_element", &[42], 7, &[42]),
            ("two_elements", &[1, 2], 1, &[2, 1]),
        ];
        type Rotate = fn(&mut Vec<i32>, i32);
        let solutions: [(&str, Rotate); 2] = [
            ("rotate", Solution::rotate),
            ("rotate_builtin", Solution::rotate_builtin),
        ];
        for &(name, nums, k, want) in cases {
            for (solution, rotate) in solutions {
                let mut nums = nums.to_vec();
                rotate(&mut nums, k);
                assert_eq!(nums, want, "{solution} case {name}");
            }
        }
    }
}
