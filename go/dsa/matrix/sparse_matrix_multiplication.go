package matrix

/**
 * 311. Sparse Matrix Multiplication
 *
 * Given mat1 (m × k) and mat2 (k × n), return their product (m × n), where
 * result[i][j] = Σ mat1[i][t] × mat2[t][j] over t in [0, k).
 *
 * Loop in i, t, j order: each nonzero mat1[i][t] adds itself times row t of
 * mat2 into row i of the result, and a zero mat1[i][t] skips that whole row
 * of mat2. Every matrix is then read and written row by row.
 *
 * Time: O(m·k·n) at worst; O(m·k + z·n), with z the nonzeros in mat1
 * Space: O(1) besides the result
 */
func multiply(mat1 [][]int, mat2 [][]int) [][]int {
	m, n := len(mat1), len(mat2[0])
	result := make([][]int, m)
	for i := range result {
		result[i] = make([]int, n)
	}

	for i, row := range mat1 {
		for t, a := range row {
			if a == 0 {
				continue // skip row t of mat2
			}
			for j, b := range mat2[t] {
				result[i][j] += a * b
			}
		}
	}
	return result
}

// multiplyCompressed skips the zeros in mat2 as well: it first stores each
// row of both matrices as its (column, value) nonzeros, so the inner loop
// meets only pairs of nonzeros. It pays off when mat2 is sparse too.
// Time: O(m·k + k·n) to compress, plus one step per pair mat1[i][t],
// mat2[t][j] that are both nonzero
// Space: O(nonzeros in mat1 and mat2) for the compressed rows
func multiplyCompressed(mat1 [][]int, mat2 [][]int) [][]int {
	type entry struct{ col, val int }
	compress := func(mat [][]int) [][]entry {
		rows := make([][]entry, len(mat))
		for i, row := range mat {
			for col, val := range row {
				if val != 0 {
					rows[i] = append(rows[i], entry{col, val})
				}
			}
		}
		return rows
	}
	sparse1, sparse2 := compress(mat1), compress(mat2)

	result := make([][]int, len(mat1))
	for i, row := range sparse1 {
		result[i] = make([]int, len(mat2[0]))
		for _, e1 := range row {
			for _, e2 := range sparse2[e1.col] { // e1.col is t, the shared index
				result[i][e2.col] += e1.val * e2.val
			}
		}
	}
	return result
}
