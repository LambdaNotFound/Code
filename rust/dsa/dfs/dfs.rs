//! LeetCode DFS problems: flood fill

pub struct Solution;

impl Solution {
    /**
     * 733. Flood Fill
     *
     * DFS from (sr, sc), repainting every cell of the starting color that is
     * 4-directionally connected to it. When color already matches, nothing
     * changes, and returning early also keeps the DFS from walking forever over
     * cells it has painted the same color.
     *
     * The DFS keeps its own stack, as every grid DFS in this folder does, so
     * its depth is bounded by the heap rather than by a thread's stack. A cell
     * is painted when it is pushed, so no cell is pushed twice.
     *
     * Time: O(m × n)
     * Space: O(m × n) for the stack when the whole image is one region
     * translated from go/dsa/dfs/dfs.go
     */
    pub fn flood_fill(mut image: Vec<Vec<i32>>, sr: i32, sc: i32, color: i32) -> Vec<Vec<i32>> {
        const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        let (sr, sc) = (sr as usize, sc as usize);
        let source = image[sr][sc];
        if source == color {
            return image;
        }

        let (m, n) = (image.len(), image[0].len());
        image[sr][sc] = color;
        let mut stack = vec![(sr, sc)];
        while let Some((row, col)) = stack.pop() {
            for (dr, dc) in DIRS {
                // a step off the top or left edge wraps to usize::MAX, so r < m catches it too
                let (r, c) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                if r < m && c < n && image[r][c] == source {
                    image[r][c] = color;
                    stack.push((r, c));
                }
            }
        }
        image
    }
}

/**
 * Tests: Go's cases from go/dsa/dfs/dfs_test.go, plus LeetCode's largest
 * image and a region that snakes through it.
 */
#[cfg(test)]
mod tests {
    use super::*;

    /// (name, image, (sr, sc, color), want)
    type Case = (&'static str, Vec<Vec<i32>>, (i32, i32, i32), Vec<Vec<i32>>);

    #[test]
    fn flood_fill() {
        // same cases as Test_floodFill in go/dsa/dfs/dfs_test.go
        let cases: [Case; 6] = [
            (
                "leetcode_example1",
                vec![vec![1, 1, 1], vec![1, 1, 0], vec![1, 0, 1]],
                (1, 1, 2),
                // the bottom-right 1 touches the region only diagonally
                vec![vec![2, 2, 2], vec![2, 2, 0], vec![2, 0, 1]],
            ),
            (
                "leetcode_example2_already_the_color",
                vec![vec![0, 0, 0], vec![0, 0, 0]],
                (0, 0, 0),
                vec![vec![0, 0, 0], vec![0, 0, 0]],
            ),
            (
                "no change needed (already new color)",
                vec![vec![0, 0, 0], vec![0, 1, 1]],
                (1, 1, 1),
                vec![vec![0, 0, 0], vec![0, 1, 1]],
            ),
            (
                "single pixel image",
                vec![vec![0]],
                (0, 0, 2),
                vec![vec![2]],
            ),
            (
                "corner start, diagonal cells stay",
                vec![vec![1, 0, 1], vec![0, 1, 0], vec![1, 0, 1]],
                (0, 0, 3),
                vec![vec![3, 0, 1], vec![0, 1, 0], vec![1, 0, 1]],
            ),
            (
                "region wraps around a cell of another color",
                vec![vec![1, 1, 1], vec![1, 0, 1], vec![1, 1, 1]],
                (2, 2, 5),
                vec![vec![5, 5, 5], vec![5, 0, 5], vec![5, 5, 5]],
            ),
        ];
        for (name, image, (sr, sc, color), want) in cases {
            assert_eq!(Solution::flood_fill(image, sr, sc, color), want, "{name}");
        }
    }

    #[test]
    fn flood_fill_largest_image() {
        // LeetCode's largest image, 50 × 50 and all one color, from the far corner
        let image = vec![vec![7; 50]; 50];
        assert_eq!(
            Solution::flood_fill(image, 49, 49, 0),
            vec![vec![0; 50]; 50]
        );
    }

    #[test]
    fn flood_fill_serpentine_region() {
        // rows 0, 2, 4, ... are full; odd rows open at alternate ends, so the
        // region is one path of 1,275 cells snaking through a 50 × 50 image
        let mut image = vec![vec![0; 50]; 50];
        for (row, cells) in image.iter_mut().enumerate() {
            if row.is_multiple_of(2) {
                cells.fill(1);
            } else if row % 4 == 1 {
                cells[49] = 1;
            } else {
                cells[0] = 1;
            }
        }
        let want: Vec<Vec<i32>> = image
            .iter()
            .map(|cells| cells.iter().map(|&v| if v == 1 { 9 } else { 0 }).collect())
            .collect();
        assert_eq!(Solution::flood_fill(image, 0, 0, 9), want);
    }
}
