// Package backtracking holds the choose / explore / un-choose templates:
// subsets, permutations, combination sums, grid word search, and constraint
// placement (N-Queens). Lines marked SLOT change from problem to problem.
package backtracking

import "slices"

// SubsetsWithDup returns every distinct subset of nums, sorting nums in place.
// Each call records the current path, then tries each later index as the next
// element. Skipping a value equal to its left neighbor at the same depth
// removes duplicate subsets. 78, 90; 77 records only paths of length k.
func SubsetsWithDup(nums []int) [][]int {
	slices.Sort(nums)
	var res [][]int
	var path []int
	var dfs func(start int)
	dfs = func(start int) {
		res = append(res, slices.Clone(path)) // SLOT: when to record
		for i := start; i < len(nums); i++ {
			if i > start && nums[i] == nums[i-1] {
				continue // same value at the same depth: a duplicate branch
			}
			path = append(path, nums[i]) // choose
			dfs(i + 1)                   // explore
			path = path[:len(path)-1]    // un-choose
		}
	}
	dfs(0)
	return res
}

// PermuteUnique returns every distinct ordering of nums, sorting nums in place.
// used marks indices already on the path. A duplicate value goes on only after
// its left twin, so equal values keep one relative order. 46, 47.
func PermuteUnique(nums []int) [][]int {
	slices.Sort(nums)
	var res [][]int
	path := make([]int, 0, len(nums))
	used := make([]bool, len(nums))
	var dfs func()
	dfs = func() {
		if len(path) == len(nums) { // SLOT: is the path complete?
			res = append(res, slices.Clone(path))
			return
		}
		for i, v := range nums {
			if used[i] || i > 0 && nums[i] == nums[i-1] && !used[i-1] {
				continue
			}
			used[i] = true
			path = append(path, v)
			dfs()
			path = path[:len(path)-1]
			used[i] = false
		}
	}
	dfs()
	return res
}

// CombinationSum returns every combination of candidates, each usable any
// number of times, that sums to target. Sorting lets the first candidate that
// is too large end the loop. 39; 40 recurses with i+1 and skips duplicates.
func CombinationSum(candidates []int, target int) [][]int {
	slices.Sort(candidates)
	var res [][]int
	var path []int
	var dfs func(start, remain int)
	dfs = func(start, remain int) {
		if remain == 0 {
			res = append(res, slices.Clone(path))
			return
		}
		for i := start; i < len(candidates) && candidates[i] <= remain; i++ { // SLOT: prune
			path = append(path, candidates[i])
			dfs(i, remain-candidates[i]) // SLOT: i reuses the candidate, i+1 doesn't
			path = path[:len(path)-1]
		}
	}
	dfs(0, target)
	return res
}

// Exist reports whether word can be traced through edge-adjacent cells of
// board without reusing a cell. The cell is marked in place while it is on
// the path and restored on the way back. 79; 212 walks a trie instead.
func Exist(board [][]byte, word string) bool {
	rows, cols := len(board), len(board[0])
	var dfs func(r, c, i int) bool
	dfs = func(r, c, i int) bool {
		if i == len(word) {
			return true
		}
		if r < 0 || r >= rows || c < 0 || c >= cols || board[r][c] != word[i] {
			return false
		}
		saved := board[r][c]
		board[r][c] = '#' // choose: mark visited
		found := dfs(r+1, c, i+1) || dfs(r-1, c, i+1) || dfs(r, c+1, i+1) || dfs(r, c-1, i+1)
		board[r][c] = saved // un-choose
		return found
	}
	for r := range rows {
		for c := range cols {
			if dfs(r, c, 0) {
				return true
			}
		}
	}
	return false
}

// TotalNQueens counts the placements of n non-attacking queens. One queen per
// row; sets of used columns and diagonals make each check O(1). 51, 52; 37
// (Sudoku) fills cells instead of rows, with row, column and box sets.
func TotalNQueens(n int) int {
	cols := make([]bool, n)
	diag := make([]bool, 2*n) // indexed by r+c
	anti := make([]bool, 2*n) // indexed by r-c+n
	count := 0
	var place func(r int)
	place = func(r int) {
		if r == n {
			count++ // SLOT: 51 records the board here
			return
		}
		for c := range n {
			if cols[c] || diag[r+c] || anti[r-c+n] {
				continue
			}
			cols[c], diag[r+c], anti[r-c+n] = true, true, true
			place(r + 1)
			cols[c], diag[r+c], anti[r-c+n] = false, false, false
		}
	}
	place(0)
	return count
}
