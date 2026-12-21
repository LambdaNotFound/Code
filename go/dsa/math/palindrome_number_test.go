package math

import (
	"math"
	"math/rand/v2"
	"strconv"
	"testing"

	"github.com/stretchr/testify/assert"
)

func isPalindromeByString(x int) bool {
	s := strconv.Itoa(x)
	for l, r := 0, len(s)-1; l < r; l, r = l+1, r-1 {
		if s[l] != s[r] {
			return false
		}
	}
	return true
}

func Test_isPalindrome(t *testing.T) {
	tests := []struct {
		name     string
		x        int
		expected bool
	}{
		{"example 1", 121, true},
		{"example 2: the minus sign counts", -121, false},
		{"example 3: 01 is not 10", 10, false},
		{"zero", 0, true},
		{"one digit", 7, true},
		{"even digit count", 1221, true},
		{"halves differ", 1231, false},
		{"trailing zeros", 1000, false},
		{"largest ten-digit palindrome in range", 2147447412, true},
		{"largest x", math.MaxInt32, false},
		{"smallest x", math.MinInt32, false},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, isPalindrome(tc.x))
		})
	}
}

func Test_isPalindrome_matchesString(t *testing.T) {
	for x := -200; x <= 20000; x++ {
		assert.Equal(t, isPalindromeByString(x), isPalindrome(x), "x=%d", x)
	}
	r := rand.New(rand.NewPCG(9, 0))
	for range 5000 {
		x := int(int32(r.Uint32()))
		assert.Equal(t, isPalindromeByString(x), isPalindrome(x), "x=%d", x)
	}
}
