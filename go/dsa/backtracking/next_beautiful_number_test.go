package backtracking

import (
	"math/rand/v2"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

var nextBeautifulNumberFuncs = map[string]func(int) int{
	"backtracking": nextBeautifulNumber,
	"naive":        nextBeautifulNumberNaive,
}

// balancedUpTo lists every balanced number up to limit by counting each
// number's digits in its decimal string, independently of both solutions.
func balancedUpTo(limit int) []int {
	var out []int
	for x := 1; x <= limit; x++ {
		s := strconv.Itoa(x)
		ok := true
		for i := range len(s) {
			if strings.Count(s, s[i:i+1]) != int(s[i]-'0') {
				ok = false
				break
			}
		}
		if ok {
			out = append(out, x)
		}
	}
	return out
}

func Test_nextBeautifulNumber(t *testing.T) {
	tests := []struct {
		name     string
		n        int
		expected int
	}{
		{"example 1: 1 is balanced but not greater", 1, 22},
		{"example 2", 1000, 1333},
		{"example 3: 3111 has three 1s", 3000, 3133},
		{"smallest n", 0, 1},
		{"just below a balanced number", 1332, 1333},
		{"balanced n: 2222 has four 2s", 1333, 3133},
		{"after the last 4-digit permutation of 1333", 3331, 4444},
		{"13333 has four 3s", 13000, 14444},
		{"just below 666666", 666665, 666666},
		{"widest gap: 666666 is the largest 6-digit one", 666666, 1224444},
		{"largest n", 1000000, 1224444},
	}

	for name, next := range nextBeautifulNumberFuncs {
		for _, tc := range tests {
			t.Run(name+"/"+tc.name, func(t *testing.T) {
				assert.Equal(t, tc.expected, next(tc.n))
			})
		}
	}
}

func Test_nextBeautifulNumber_matchesCounting(t *testing.T) {
	balanced := balancedUpTo(1224444)
	assert.Len(t, balanced, 110) // 1224444 is the 110th
	want := func(n int) int {
		i, _ := slices.BinarySearch(balanced, n+1)
		return balanced[i]
	}

	// n just below and at every balanced number in range, then random n
	ns := []int{}
	for _, b := range balanced {
		if b <= 1000000 {
			ns = append(ns, b-1, b)
		}
	}
	r := rand.New(rand.NewPCG(2048, 0))
	for range 200 {
		ns = append(ns, r.IntN(1000001))
	}

	for name, next := range nextBeautifulNumberFuncs {
		for _, n := range ns {
			assert.Equal(t, want(n), next(n), "%s, n=%d", name, n)
		}
	}
}
