package dfs

/**
 * 733. Flood Fill
 *
 * DFS from (sr, sc), repainting every cell of the starting color that is
 * 4-directionally connected to it. When color already matches, nothing
 * changes, and returning early also keeps the DFS from walking forever over
 * cells it has painted the same color.
 *
 * Time: O(m × n)
 * Space: O(m × n) for the recursion when the whole image is one region
 */
func floodFill(image [][]int, sr int, sc int, color int) [][]int {
	sourceColor := image[sr][sc]
	if sourceColor == color {
		return image
	}

	var dfs func(x, y int)
	dfs = func(x, y int) {
		if x < 0 || x >= len(image) || y < 0 || y >= len(image[0]) ||
			image[x][y] != sourceColor {
			return
		}
		image[x][y] = color
		dfs(x-1, y)
		dfs(x+1, y)
		dfs(x, y-1)
		dfs(x, y+1)
	}
	dfs(sr, sc)
	return image
}
