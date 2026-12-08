package math

import (
	"math"
	"math/rand/v2"
	"testing"

	"github.com/stretchr/testify/assert"
)

// assertClose allows a relative error of 1e-9: each squaring roughly doubles
// the rounding error, so x^n's error grows with n, not with x^n's size.
func assertClose(t *testing.T, expected, actual float64, msgAndArgs ...any) {
	t.Helper()
	if expected == 0 {
		assert.Zero(t, actual, msgAndArgs...)
		return
	}
	assert.InEpsilon(t, expected, actual, 1e-9, msgAndArgs...)
}

func Test_myPow(t *testing.T) {
	testCases := []struct {
		name     string
		x        float64
		n        int
		expected float64
	}{
		{"positive_exponent", 2.0, 10, 1024.0},
		{"zero_exponent", 2.0, 0, 1.0},
		{"one_exponent", 5.0, 1, 5.0},
		{"negative_exponent", 2.0, -2, 0.25},
		{"base_one", 1.0, 1000, 1.0},
		{"base_zero", 0.0, 5, 0.0},
		{"fractional_base", 0.5, 3, 0.125},
		{"negative_base_even", -2.0, 4, 16.0},
		{"negative_base_odd", -2.0, 3, -8.0},
		{"large_exponent", 1.00001, 100000, math.Pow(1.00001, 100000)},
		// LeetCode's extreme n: -2³¹ overflows when negated in 32 bits
		{"min_int32_base_one", 1.0, math.MinInt32, 1.0},
		{"min_int32_base_minus_one", -1.0, math.MinInt32, 1.0},
		{"min_int32_base_two", 2.0, math.MinInt32, 0.0},
		{"max_int32_base_minus_one", -1.0, math.MaxInt32, -1.0},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assertClose(t, tc.expected, myPow(tc.x, tc.n))
			assertClose(t, tc.expected, myPowRecursive(tc.x, tc.n))
		})
	}
}

func Test_myPow_matchesMathPow(t *testing.T) {
	r := rand.New(rand.NewPCG(50, 0))
	checked := 0
	for trial := 0; trial < 2000; trial++ {
		var x float64
		var n int
		if trial%2 == 0 {
			x, n = r.Float64()*4-2, r.IntN(401)-200 // -2 < x < 2, |n| <= 200
		} else {
			x, n = 0.99+r.Float64()*0.02, r.IntN(20_001)-10_000 // x near 1, |n| <= 10⁴
		}
		expected := math.Pow(x, float64(n))
		if expected == 0 || math.Abs(expected) > 1e4 { // LeetCode: |x^n| <= 10⁴
			continue
		}
		checked++
		assertClose(t, expected, myPow(x, n), "%v^%d", x, n)
		assertClose(t, expected, myPowRecursive(x, n), "%v^%d", x, n)
	}
	assert.Greater(t, checked, 1000)
}
