package twopointers

import (
	"math/rand"
	"slices"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

var pushDominoesFuncs = []struct {
	name string
	fn   func(string) string
}{
	{"pushDominoes", pushDominoes},
	{"pushDominoesForces", pushDominoesForces},
}

func Test_pushDominoes(t *testing.T) {
	tests := []struct {
		input    string
		expected string
	}{
		{"RR.L", "RR.L"},                     // LC example 1: R.L with one standing between
		{".L.R...LR..L..", "LL.RR.LLRRLL.."}, // LC example 2
		{"R.R.L", "RRR.L"},                   // chained R push
		{"L.R", "L.R"},                       // L...R stays neutral
		{"R.L", "R.L"},                       // span=1, R...L: 0R + 1dot + 0L, middle stays
		{"R..L", "RRLL"},                     // span=2, R...L: 1R + 1L, no middle dot
		{"R...L", "RR.LL"},                   // span=3, R...L: 1R + 1dot + 1L
		{".....", "....."},                   // all standing
		{"LLLLL", "LLLLL"},                   // all L
		{"RRRRR", "RRRRR"},                   // all R
		{"R", "R"},                           // single R
		{"L", "L"},                           // single L
		{".", "."},                           // single standing
		{"LR", "LR"},                         // adjacent L R, nothing moves
		{"RL", "RL"},                         // adjacent R L, already fallen
		{"R....L", "RRRLLL"},                 // span=4, R...L: 2R + 2L, anchor chars included
		{"..R..", "..RRR"},                   // R falls right to the end
		{"..L..", "LLL.."},                   // L falls left to the start
	}

	for _, f := range pushDominoesFuncs {
		for _, tt := range tests {
			t.Run(f.name+"/"+tt.input, func(t *testing.T) {
				assert.Equal(t, tt.expected, f.fn(tt.input))
			})
		}
	}
}

// pushDominoesBrute plays the dominoes one second at a time until nothing
// changes: a standing domino falls toward a single neighbour leaning on it.
func pushDominoesBrute(dominoes string) string {
	cur := []byte(dominoes)
	for {
		next := slices.Clone(cur)
		for i := range cur {
			if cur[i] != '.' {
				continue
			}
			fromLeft := i > 0 && cur[i-1] == 'R'
			fromRight := i+1 < len(cur) && cur[i+1] == 'L'
			if fromLeft && !fromRight {
				next[i] = 'R'
			} else if fromRight && !fromLeft {
				next[i] = 'L'
			}
		}
		if slices.Equal(next, cur) {
			return string(cur)
		}
		cur = next
	}
}

func randomDominoes(r *rand.Rand, n int, standing int) string {
	b := make([]byte, n)
	for i := range b {
		if r.Intn(standing+2) < standing {
			b[i] = '.'
		} else {
			b[i] = "LR"[r.Intn(2)]
		}
	}
	return string(b)
}

func Test_pushDominoes_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(4))
	for iter := 0; iter < 3000; iter++ {
		dominoes := randomDominoes(r, 1+r.Intn(12), 1+r.Intn(4))
		want := pushDominoesBrute(dominoes)
		for _, f := range pushDominoesFuncs {
			if !assert.Equal(t, want, f.fn(dominoes), "%s(%q)", f.name, dominoes) {
				return
			}
		}
	}
}

func Test_pushDominoes_largeInputs(t *testing.T) {
	// LeetCode's limit: 10^5 dominoes
	const n = 100000
	middle := "R" + strings.Repeat(".", n-2) + "L" // even gap: they meet
	odd := "R" + strings.Repeat(".", n-3) + "L"    // odd gap: the middle one stands
	random := randomDominoes(rand.New(rand.NewSource(5)), n, 8)
	small := randomDominoes(rand.New(rand.NewSource(6)), 2000, 8)
	for _, f := range pushDominoesFuncs {
		t.Run(f.name, func(t *testing.T) {
			assert.Equal(t, strings.Repeat("R", n/2)+strings.Repeat("L", n/2), f.fn(middle))
			assert.Equal(t, strings.Repeat("R", n/2-1)+"."+strings.Repeat("L", n/2-1), f.fn(odd))
			assert.Equal(t, pushDominoesBrute(small), f.fn(small))
		})
	}
	assert.Equal(t, pushDominoesForces(random), pushDominoes(random))
}
