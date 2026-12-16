package dp

import (
	"fmt"
	"testing"
)

func ExampleRob() {
	for _, nums := range [][]int{{1, 2, 3, 1}, {2, 7, 9, 3, 1}, {2, 1, 1, 2}} {
		fmt.Println(RobNaive(nums), RobMemo(nums), RobTable(nums), Rob(nums), RobHouses(nums))
	}
	// Output:
	// 4 4 4 4 [0 2]
	// 12 12 12 12 [0 2 4]
	// 4 4 4 4 [0 3]
}

// TestRobAgree checks the four versions against each other on every array
// of length 1..8 with values 0..3, and that RobHouses picks non-adjacent
// houses worth the optimum.
func TestRobAgree(t *testing.T) {
	var gen func(prefix []int)
	gen = func(prefix []int) {
		if len(prefix) > 0 {
			want := RobNaive(prefix)
			if RobMemo(prefix) != want || RobTable(prefix) != want || Rob(prefix) != want {
				t.Fatalf("%v: versions disagree", prefix)
			}
			sum, last := 0, -2
			for _, h := range RobHouses(prefix) {
				if h-last < 2 {
					t.Fatalf("%v: adjacent houses", prefix)
				}
				sum, last = sum+prefix[h], h
			}
			if sum != want {
				t.Fatalf("%v: houses sum to %d, want %d", prefix, sum, want)
			}
		}
		if len(prefix) == 8 {
			return
		}
		for v := range 4 {
			gen(append(prefix, v))
		}
	}
	gen(nil)
}
