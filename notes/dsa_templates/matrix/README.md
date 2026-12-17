# Matrix

Use it for traversal orders (spiral, diagonal), in-place transforms (rotate, transpose, mark), and search in a matrix sorted along rows and columns. Grid **graph** problems (islands, shortest paths) live in [dfs](../dfs/) and [bfs](../bfs/).

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Spiral | `SpiralOrder` · `spiral_order` | four bounds shrink after each side | 54 |
| Rotate | `Rotate` · `rotate` | transpose, then reverse each row | 48 |
| In-place markers | `SetZeroes` · `set_zeroes` | row 0 and column 0 store the marks; flags save their own state | 73 (the repo keeps O(m + n) flag arrays instead) |
| Staircase search | `SearchSorted` · `search_sorted` | from the top-right, each step drops a row or a column | 240 (in [binary_search](../../../go/dsa/binary_search/)) |

Sparse Matrix Multiplication (311, in the repo) skips zero entries: for each nonzero `a[i][k]`, loop over the nonzeros of row k in b. Game of Life ([simulation](../simulation/)) uses the same in-place trick as `SetZeroes`, storing the next state in spare bits.

**Rotations:** clockwise is transpose + reverse rows. Counterclockwise is transpose + reverse the order of the rows. 180° reverses the rows' order and each row.

**Cost:** O(rows·cols) for every template except the staircase, which is O(rows + cols).

**Pitfalls**
- Spiral: after the top row and right column, check that the bounds still cross before walking the bottom row and left column. A single row or column is otherwise walked twice.
- Set zeroes: decide whether row 0 and column 0 need clearing **before** they are overwritten with markers.
- Rust: bounds that shrink from both ends underflow as `usize`, so keep `right` and `bottom` exclusive (`spiral_order`, `search_sorted`).

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/matrix](../../../go/dsa/matrix/)
