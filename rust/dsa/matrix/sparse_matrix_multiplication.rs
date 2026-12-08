//! LeetCode matrix problems: sparse matrix multiplication

pub struct Solution;

impl Solution {
    /**
     * 311. Sparse Matrix Multiplication
     *
     * Given mat1 (m × k) and mat2 (k × n), return their product (m × n), where
     * result[i][j] = Σ mat1[i][t] × mat2[t][j] over t in [0, k).
     *
     * Loop in i, t, j order: each nonzero mat1[i][t] adds itself times row t
     * of mat2 into row i of the result, and a zero mat1[i][t] skips that whole
     * row of mat2. Values are at most 100 in size and k at most 100, so a sum
     * stays within 10⁶ and fits in i32.
     *
     * Time: O(m·k·n) at worst; O(m·k + z·n), with z the nonzeros in mat1
     * Space: O(1) besides the result
     * translated from go/dsa/matrix/sparse_matrix_multiplication.go
     */
    pub fn multiply(mat1: Vec<Vec<i32>>, mat2: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let n = mat2[0].len();
        mat1.iter()
            .map(|row| {
                let mut out = vec![0; n];
                for (&a, mat2_row) in row.iter().zip(&mat2) {
                    if a != 0 {
                        // a zero skips row t of mat2
                        for (o, &b) in out.iter_mut().zip(mat2_row) {
                            *o += a * b;
                        }
                    }
                }
                out
            })
            .collect()
    }

    // multiply_compressed skips the zeros in mat2 as well: it first stores
    // each row of both matrices as its (column, value) nonzeros, so the inner
    // loop meets only pairs of nonzeros. It pays off when mat2 is sparse too.
    // Time: O(m·k + k·n) to compress, plus one step per pair mat1[i][t],
    // mat2[t][j] that are both nonzero
    // Space: O(nonzeros in mat1 and mat2) for the compressed rows
    pub fn multiply_compressed(mat1: Vec<Vec<i32>>, mat2: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        fn compress(mat: &[Vec<i32>]) -> Vec<Vec<(usize, i32)>> {
            mat.iter()
                .map(|row| {
                    row.iter()
                        .enumerate()
                        .filter(|&(_, &val)| val != 0)
                        .map(|(col, &val)| (col, val))
                        .collect()
                })
                .collect()
        }

        let n = mat2[0].len();
        let sparse2 = compress(&mat2);
        compress(&mat1)
            .iter()
            .map(|row| {
                let mut out = vec![0; n];
                for &(t, a) in row {
                    for &(j, b) in &sparse2[t] {
                        out[j] += a * b;
                    }
                }
                out
            })
            .collect()
    }
}

/**
 * Tests: Go's cases from go/dsa/matrix/sparse_matrix_test.go for both
 * versions, and checks against the plain triple loop on random sparse
 * matrices up to LeetCode's 100 × 100.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Multiply = fn(Vec<Vec<i32>>, Vec<Vec<i32>>) -> Vec<Vec<i32>>;
    const METHODS: [(&str, Multiply); 2] = [
        ("multiply", Solution::multiply),
        ("multiply_compressed", Solution::multiply_compressed),
    ];

    fn to_vecs<const N: usize>(rows: &[[i32; N]]) -> Vec<Vec<i32>> {
        rows.iter().map(|row| row.to_vec()).collect()
    }

    #[test]
    fn multiply() {
        // same cases as Test_multiplyMatrix in go/dsa/matrix/sparse_matrix_test.go
        let cases = [
            (
                to_vecs(&[[1, 0, 0], [-1, 0, 3]]),
                to_vecs(&[[7, 0, 0], [0, 0, 0], [0, 0, 1]]),
                to_vecs(&[[7, 0, 0], [-7, 0, 3]]),
            ),
            (
                to_vecs(&[[1, 0], [0, 1]]),
                to_vecs(&[[1, 0], [0, 1]]),
                to_vecs(&[[1, 0], [0, 1]]),
            ),
            (
                to_vecs(&[[0, 0], [0, 0]]),
                to_vecs(&[[1, 2], [3, 4]]),
                to_vecs(&[[0, 0], [0, 0]]),
            ),
            (to_vecs(&[[3]]), to_vecs(&[[4]]), to_vecs(&[[12]])),
            (to_vecs(&[[1, 2]]), to_vecs(&[[3], [4]]), to_vecs(&[[11]])),
            (
                to_vecs(&[[1, 1], [1, 1]]),
                to_vecs(&[[1, 1], [1, 1]]),
                to_vecs(&[[2, 2], [2, 2]]),
            ),
        ];
        for (name, multiply) in METHODS {
            for (mat1, mat2, want) in &cases {
                assert_eq!(
                    &multiply(mat1.clone(), mat2.clone()),
                    want,
                    "{name}: {mat1:?} × {mat2:?}"
                );
            }
        }
    }

    /// The plain triple loop, with no zero skipping.
    fn product_by_definition(mat1: &[Vec<i32>], mat2: &[Vec<i32>]) -> Vec<Vec<i32>> {
        mat1.iter()
            .map(|row| {
                (0..mat2[0].len())
                    .map(|j| {
                        row.iter()
                            .zip(mat2)
                            .map(|(&a, mat2_row)| a * mat2_row[j])
                            .sum()
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn multiply_matches_definition() {
        let mut state: u64 = 311;
        let mut next = move |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        // about one cell in nonzero_one_in gets a value in -100..=100
        let mut random_sparse = |rows: u64, cols: u64, nonzero_one_in: u64| -> Vec<Vec<i32>> {
            (0..rows)
                .map(|_| {
                    (0..cols)
                        .map(|_| {
                            if next(nonzero_one_in) == 0 {
                                next(201) as i32 - 100
                            } else {
                                0
                            }
                        })
                        .collect()
                })
                .collect()
        };
        let mut cases = Vec::new();
        for trial in 0..500u64 {
            let (m, k, n) = (1 + trial % 5, 1 + (trial / 5) % 5, 1 + (trial / 25) % 5);
            cases.push((
                random_sparse(m, k, 1 + trial % 3),
                random_sparse(k, n, 1 + (trial / 3) % 3),
            ));
        }
        // LeetCode's limits: 100 × 100 times 100 × 100, mostly zeros
        cases.push((random_sparse(100, 100, 20), random_sparse(100, 100, 20)));
        for (name, multiply) in METHODS {
            for (mat1, mat2) in &cases {
                let want = product_by_definition(mat1, mat2);
                assert!(
                    multiply(mat1.clone(), mat2.clone()) == want,
                    "{name}: {mat1:?} × {mat2:?}"
                );
            }
        }
    }
}
