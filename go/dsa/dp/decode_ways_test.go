package dp

import (
	"math/rand/v2"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_numDecodings(t *testing.T) {
	tests := []struct {
		name     string
		s        string
		expected int
	}{
		{name: "example1", s: "12", expected: 2},     // "AB" or "L"
		{name: "example2", s: "226", expected: 3},    // "BZ", "VF", "BBF"
		{name: "leading_zero", s: "06", expected: 0}, // 0 can't map to any letter
		{name: "single_digit", s: "1", expected: 1},
		{name: "single_nine", s: "9", expected: 1},
		{name: "double_zero", s: "00", expected: 0},
		{name: "ten", s: "10", expected: 1},            // only "J"
		{name: "twenty_six", s: "26", expected: 2},     // "BF" or "Z"
		{name: "twenty_seven", s: "27", expected: 1},   // only "BG" (27>26)
		{name: "long_string", s: "11106", expected: 2}, // "AAJF" or "KJF"
		{name: "all_ones", s: "1111", expected: 5},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, numDecodings(tt.s))
			assert.Equal(t, tt.expected, numDecodingsNaive(tt.s))
			assert.Equal(t, tt.expected, numDecodingsTopDownMemo(tt.s))
		})
	}
}

func Test_numDecodings_versionsAgree(t *testing.T) {
	r := rand.New(rand.NewPCG(91, 0))
	digits := "0112222333456789" // more 1s and 2s, so two-digit codes are common
	for trial := 0; trial < 300; trial++ {
		var b strings.Builder
		for range 1 + r.IntN(20) { // short enough for the naive version
			b.WriteByte(digits[r.IntN(len(digits))])
		}
		s := b.String()
		want := numDecodingsNaive(s)
		assert.Equal(t, want, numDecodings(s), "%q", s)
		assert.Equal(t, want, numDecodingsTopDownMemo(s), "%q", s)
	}
}

func Test_numDecodings_longestString(t *testing.T) {
	// LeetCode's longest string, 100 characters, kept to an answer that fits
	// in 32 bits: forty 1s decode in Fib(41) ways, and each "10" in one
	s := strings.Repeat("1", 40) + strings.Repeat("10", 30)
	assert.Equal(t, 165_580_141, numDecodings(s))
	assert.Equal(t, 165_580_141, numDecodingsTopDownMemo(s))
}
