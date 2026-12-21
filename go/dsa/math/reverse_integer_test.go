package math

import (
	"math"
	"math/rand/v2"
	"strconv"
	"testing"

	"github.com/stretchr/testify/assert"
)

// reverseByString answers 7 with strings and 64-bit integers.
func reverseByString(x int) int {
	sign := 1
	if x < 0 {
		sign, x = -1, -x
	}
	digits := []byte(strconv.Itoa(x))
	for l, r := 0, len(digits)-1; l < r; l, r = l+1, r-1 {
		digits[l], digits[r] = digits[r], digits[l]
	}
	reversed, _ := strconv.Atoi(string(digits))
	reversed *= sign
	if reversed > math.MaxInt32 || reversed < math.MinInt32 {
		return 0
	}
	return reversed
}

func Test_reverse(t *testing.T) {
	tests := []struct {
		name     string
		x        int
		expected int
	}{
		{"example 1", 123, 321},
		{"example 2: negative", -123, -321},
		{"example 3: trailing zero is dropped", 120, 21},
		{"zero", 0, 0},
		{"largest x overflows", math.MaxInt32, 0},
		{"smallest x overflows", math.MinInt32, 0},
		{"largest result with ten digits", 1463847412, 2147483641},
		{"smallest result with ten digits", -1463847412, -2147483641},
		{"2147483651 is out of range", 1563847412, 0},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, reverse(tc.x))
		})
	}
}

func Test_reverse_matchesString(t *testing.T) {
	for x := -2000; x <= 2000; x++ {
		assert.Equal(t, reverseByString(x), reverse(x), "x=%d", x)
	}
	r := rand.New(rand.NewPCG(7, 0))
	for range 20000 {
		x := int(int32(r.Uint32()))
		assert.Equal(t, reverseByString(x), reverse(x), "x=%d", x)
	}
}
