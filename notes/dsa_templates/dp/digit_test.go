package dp

import (
	"fmt"
	"strings"
	"testing"
)

func ExampleCountDigitOne() {
	fmt.Println(CountDigitOne(13), CountDigitOne(0), CountDigitOne(100))
	// Output: 6 0 21
}

// TestCountDigitOneBrute checks the digit DP against counting directly.
func TestCountDigitOneBrute(t *testing.T) {
	ones := 0
	for n := 0; n <= 3000; n++ {
		ones += strings.Count(fmt.Sprint(n), "1")
		if got := CountDigitOne(n); got != ones {
			t.Fatalf("CountDigitOne(%d) = %d, want %d", n, got, ones)
		}
	}
}
