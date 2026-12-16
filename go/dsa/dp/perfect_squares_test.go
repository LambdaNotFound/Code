package dp

import (
	"math"
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

// squaresByTheorem answers 279 with number theory instead of DP. Lagrange:
// every n is a sum of four squares. Legendre: n needs all four exactly when
// n = 4^a(8b+7). Otherwise n needs one if it is a square, two if n - a² is a
// square for some a, and three if neither.
func squaresByTheorem(n int) int {
	isSquare := func(x int) bool {
		r := int(math.Sqrt(float64(x)))
		return r*r == x || (r+1)*(r+1) == x
	}
	if isSquare(n) {
		return 1
	}
	for a := 1; a*a <= n; a++ {
		if isSquare(n - a*a) {
			return 2
		}
	}
	m := n
	for m%4 == 0 {
		m /= 4
	}
	if m%8 == 7 {
		return 4
	}
	return 3
}

func assertSquaresSumTo(t *testing.T, squares []int, n, count int) {
	t.Helper()
	assert.Len(t, squares, count)
	sum := 0
	for _, s := range squares {
		r := int(math.Sqrt(float64(s)))
		assert.True(t, r*r == s || (r+1)*(r+1) == s, "%d is not a square", s)
		sum += s
	}
	assert.Equal(t, n, sum)
}

func Test_numSquares(t *testing.T) {
	tests := []struct {
		name     string
		n        int
		expected int
	}{
		{"example 1: 4+4+4, where greedy 9+1+1+1 takes four", 12, 3},
		{"example 2: 4+9", 13, 2},
		{"smallest n", 1, 1},
		{"a square", 16, 1},
		{"largest n is 100²", 10000, 1},
		{"1+1", 2, 2},
		{"1+9", 10, 2},
		{"1+1+1", 3, 3},
		{"1+1+9", 11, 3},
		{"8b+7 needs four", 7, 4},
		{"4·7 needs four", 28, 4},
		{"9999 = 8·1249 + 7 needs four", 9999, 4},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, numSquares(tc.n))
			assertSquaresSumTo(t, numSquaresWithList(tc.n), tc.n, tc.expected)
		})
	}
}

func Test_numSquares_matchesTheorem(t *testing.T) {
	ns := []int{}
	for n := 1; n <= 400; n++ {
		ns = append(ns, n)
	}
	r := rand.New(rand.NewPCG(279, 0))
	for range 20 {
		ns = append(ns, 1+r.IntN(10000))
	}

	for _, n := range ns {
		want := squaresByTheorem(n)
		assert.Equal(t, want, numSquares(n), "n=%d", n)
		assertSquaresSumTo(t, numSquaresWithList(n), n, want)
	}
}
