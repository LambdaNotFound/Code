package twopointers

import (
	"math/rand"
	"slices"
	"sort"
	"strconv"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_maxArea(t *testing.T) {
	testCases := []struct {
		name     string
		height   []int
		expected int
	}{
		{"leetcode_example1", []int{1, 8, 6, 2, 5, 4, 8, 3, 7}, 49},
		{"leetcode_example2", []int{1, 1}, 1},
		{"zero_height_end", []int{0, 5, 5}, 5},
		{"tallest_not_widest", []int{1, 10, 10, 1}, 10},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, maxArea(tc.height))
		})
	}
}

func Test_twoSum(t *testing.T) {
	testCases := []struct {
		name     string
		numbers  []int
		target   int
		expected []int
	}{
		{"leetcode_example1", []int{2, 7, 11, 15}, 9, []int{1, 2}},
		{"leetcode_example2", []int{2, 3, 4}, 6, []int{1, 3}},
		{"leetcode_example3", []int{-1, 0}, -1, []int{1, 2}},
		{"pair_at_the_ends", []int{1, 2, 3, 4, 9}, 10, []int{1, 5}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, twoSum(tc.numbers, tc.target))
		})
	}
}

func Test_threeSum(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		expected [][]int
	}{
		{"leetcode_example1", []int{-1, 0, 1, 2, -1, -4}, [][]int{{-1, -1, 2}, {-1, 0, 1}}},
		{"leetcode_example2", []int{0, 1, 1}, [][]int{}},
		{"leetcode_example3", []int{0, 0, 0}, [][]int{{0, 0, 0}}},
		{"duplicates_everywhere", []int{-2, 0, 0, 2, 2, -2, 0}, [][]int{{-2, 0, 2}, {0, 0, 0}}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.ElementsMatch(t, tc.expected, threeSum(tc.nums))
		})
	}
}

func Test_threeSumClosest(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		target   int
		expected int
	}{
		{"leetcode_example1", []int{-1, 2, 1, -4}, 1, 2},
		{"leetcode_example2", []int{0, 0, 0}, 1, 0},
		{"exact_hit", []int{1, 2, 3, 4}, 9, 9},
		{"all_below", []int{1, 1, 1, 1}, 100, 3},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, threeSumClosest(tc.nums, tc.target))
		})
	}
}

func Test_sortColors(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		expected []int
	}{
		{"leetcode_example1", []int{2, 0, 2, 1, 1, 0}, []int{0, 0, 1, 1, 2, 2}},
		{"leetcode_example2", []int{2, 0, 1}, []int{0, 1, 2}},
		{"single", []int{1}, []int{1}},
		{"all_twos", []int{2, 2, 2}, []int{2, 2, 2}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			sortColors(tc.nums)
			assert.Equal(t, tc.expected, tc.nums)
		})
	}
}

func Test_sortedSquares(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		expected []int
	}{
		{"leetcode_example1", []int{-4, -1, 0, 3, 10}, []int{0, 1, 9, 16, 100}},
		{"leetcode_example2", []int{-7, -3, 2, 3, 11}, []int{4, 9, 9, 49, 121}},
		{"all_negative", []int{-3, -2, -1}, []int{1, 4, 9}},
		{"single", []int{-5}, []int{25}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, sortedSquares(tc.nums))
		})
	}
}

func Test_moveZeroes(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		expected []int
	}{
		{"leetcode_example1", []int{0, 1, 0, 3, 12}, []int{1, 3, 12, 0, 0}},
		{"leetcode_example2", []int{0}, []int{0}},
		{"no_zeros", []int{1, 2}, []int{1, 2}},
		{"zeros_at_end", []int{1, 0, 0}, []int{1, 0, 0}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			moveZeroes(tc.nums)
			assert.Equal(t, tc.expected, tc.nums)
		})
	}
}

func Test_removeElement(t *testing.T) {
	testCases := []struct {
		name     string
		nums     []int
		val      int
		expected []int // the kept numbers, in any order
	}{
		{"leetcode_example1", []int{3, 2, 2, 3}, 3, []int{2, 2}},
		{"leetcode_example2", []int{0, 1, 2, 2, 3, 0, 4, 2}, 2, []int{0, 1, 3, 0, 4}},
		{"empty", []int{}, 1, []int{}},
		{"all_removed", []int{4, 4}, 4, []int{}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			k := removeElement(tc.nums, tc.val)
			assert.ElementsMatch(t, tc.expected, tc.nums[:k])
		})
	}
}

func Test_validWordAbbreviation(t *testing.T) {
	testCases := []struct {
		name     string
		word     string
		abbr     string
		expected bool
	}{
		{"leetcode_example1", "internationalization", "i12iz4n", true},
		{"leetcode_example2", "apple", "a2e", false},
		{"whole_word_as_number", "substitution", "12", true},
		{"leading_zero", "substitution", "s010n", false},
		{"zero_alone", "a", "0a", false},
		{"skip_past_end", "hi", "h2", false},
		{"split_numbers", "substitution", "sub4u4", true},
		{"no_abbreviation", "word", "word", true},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.expected, validWordAbbreviation(tc.word, tc.abbr))
		})
	}
}

func randomInts(r *rand.Rand, n, lo, hi int) []int {
	nums := make([]int, n)
	for i := range nums {
		nums[i] = lo + r.Intn(hi-lo+1)
	}
	return nums
}

func absInt(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

func maxAreaBrute(height []int) int {
	best := 0
	for i := range height {
		for j := i + 1; j < len(height); j++ {
			best = max(best, min(height[i], height[j])*(j-i))
		}
	}
	return best
}

// threeSumBrute checks every pair against a count of the values after it,
// and returns the distinct sorted triplets in sorted order.
func threeSumBrute(nums []int) [][]int {
	seen := map[[3]int]bool{}
	for i := range nums {
		later := map[int]bool{}
		for j := len(nums) - 1; j > i; j-- {
			if later[-nums[i]-nums[j]] {
				t := []int{nums[i], nums[j], -nums[i] - nums[j]}
				sort.Ints(t)
				seen[[3]int{t[0], t[1], t[2]}] = true
			}
			later[nums[j]] = true
		}
	}
	out := [][]int{}
	for t := range seen {
		out = append(out, []int{t[0], t[1], t[2]})
	}
	sort.Slice(out, func(a, b int) bool { return slices.Compare(out[a], out[b]) < 0 })
	return out
}

func sortedTriplets(triplets [][]int) [][]int {
	out := slices.Clone(triplets)
	sort.Slice(out, func(a, b int) bool { return slices.Compare(out[a], out[b]) < 0 })
	return out
}

// closestDistanceBrute returns the smallest |a + b + c - target|.
func closestDistanceBrute(nums []int, target int) int {
	best := 1 << 62
	for i := range nums {
		for j := i + 1; j < len(nums); j++ {
			for k := j + 1; k < len(nums); k++ {
				best = min(best, absInt(nums[i]+nums[j]+nums[k]-target))
			}
		}
	}
	return best
}

// abbreviations lists every valid abbreviation of word: each run of
// replaced letters becomes its length, and two runs are never adjacent.
func abbreviations(word string) map[string]bool {
	out := map[string]bool{}
	var build func(i int, acc string, afterNumber bool)
	build = func(i int, acc string, afterNumber bool) {
		if i == len(word) {
			out[acc] = true
			return
		}
		build(i+1, acc+word[i:i+1], false)
		if !afterNumber {
			for j := i + 1; j <= len(word); j++ {
				build(j, acc+strconv.Itoa(j-i), true)
			}
		}
	}
	build(0, "", false)
	return out
}

func Test_twoPointers_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	for iter := 0; iter < 3000; iter++ {
		// 11
		height := randomInts(r, 2+r.Intn(9), 0, 9)
		assert.Equal(t, maxAreaBrute(height), maxArea(height), "maxArea(%v)", height)

		// 15
		nums := randomInts(r, 3+r.Intn(8), -4, 4)
		want := threeSumBrute(nums)
		assert.Equal(t, want, sortedTriplets(threeSum(slices.Clone(nums))), "threeSum(%v)", nums)

		// 16
		nums = randomInts(r, 3+r.Intn(6), -10, 10)
		target := r.Intn(61) - 30
		got := threeSumClosest(slices.Clone(nums), target)
		assert.Equal(t, closestDistanceBrute(nums, target), absInt(got-target), "threeSumClosest(%v, %d)", nums, target)

		// 167: a pair is planted, so one exists; any pair found must sum right
		sorted := randomInts(r, 2+r.Intn(9), -10, 10)
		sort.Ints(sorted)
		i, j := r.Intn(len(sorted)-1), 0
		j = i + 1 + r.Intn(len(sorted)-i-1)
		target = sorted[i] + sorted[j]
		pair := twoSum(sorted, target)
		if assert.Len(t, pair, 2, "twoSum(%v, %d)", sorted, target) {
			assert.Less(t, pair[0], pair[1])
			assert.Equal(t, target, sorted[pair[0]-1]+sorted[pair[1]-1])
		}

		// 75
		colors := randomInts(r, 1+r.Intn(12), 0, 2)
		wantColors := slices.Clone(colors)
		sort.Ints(wantColors)
		sortColors(colors)
		assert.Equal(t, wantColors, colors)

		// 977
		nums = randomInts(r, 1+r.Intn(10), -10, 10)
		sort.Ints(nums)
		squares := make([]int, len(nums))
		for k, v := range nums {
			squares[k] = v * v
		}
		sort.Ints(squares)
		assert.Equal(t, squares, sortedSquares(nums), "sortedSquares(%v)", nums)

		// 283
		nums = randomInts(r, 1+r.Intn(10), 0, 3)
		wantMoved := []int{}
		for _, v := range nums {
			if v != 0 {
				wantMoved = append(wantMoved, v)
			}
		}
		for len(wantMoved) < len(nums) {
			wantMoved = append(wantMoved, 0)
		}
		moveZeroes(nums)
		assert.Equal(t, wantMoved, nums)

		// 27
		nums = randomInts(r, r.Intn(11), 0, 3)
		val := r.Intn(4)
		kept := []int{}
		for _, v := range nums {
			if v != val {
				kept = append(kept, v)
			}
		}
		k := removeElement(nums, val)
		assert.ElementsMatch(t, kept, nums[:k])
	}
}

func Test_validWordAbbreviation_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(2))
	for iter := 0; iter < 1000; iter++ {
		b := make([]byte, 1+r.Intn(6))
		for i := range b {
			b[i] = "ab"[r.Intn(2)]
		}
		word := string(b)
		valid := abbreviations(word)
		for abbr := range valid {
			if !assert.True(t, validWordAbbreviation(word, abbr), "%q %q", word, abbr) {
				return
			}
		}
		// random strings of letters and small digits: true only if valid
		for k := 0; k < 10; k++ {
			a := make([]byte, 1+r.Intn(5))
			for i := range a {
				a[i] = "ab0123"[r.Intn(6)]
			}
			if !assert.Equal(t, valid[string(a)], validWordAbbreviation(word, string(a)), "%q %q", word, a) {
				return
			}
		}
	}
}

func Test_twoPointers_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(3))

	// 11: 10^5 heights up to 10^4; the two tallest lines at the ends win
	height := randomInts(r, 100000, 0, 9999)
	height[0], height[len(height)-1] = 10000, 10000
	assert.Equal(t, 10000*99999, maxArea(height))
	small := randomInts(r, 3000, 0, 10000)
	assert.Equal(t, maxAreaBrute(small), maxArea(small))

	// 15: 3000 numbers in [-10^5, 10^5], and 3000 zeros
	nums := randomInts(r, 3000, -100000, 100000)
	assert.Equal(t, threeSumBrute(nums), sortedTriplets(threeSum(slices.Clone(nums))))
	assert.Equal(t, [][]int{{0, 0, 0}}, threeSum(make([]int, 3000)))

	// 16: 500 numbers in [-1000, 1000], target in [-10^4, 10^4]
	nums = randomInts(r, 500, -1000, 1000)
	target := 1234
	got := threeSumClosest(slices.Clone(nums), target)
	assert.Equal(t, closestDistanceBrute(nums, target), absInt(got-target))

	// 167: 3·10^4 numbers in [-1000, 1000]; only 3 + 7 makes 10
	sortedNums := make([]int, 0, 30000)
	for len(sortedNums) < 14999 {
		sortedNums = append(sortedNums, -1000)
	}
	sortedNums = append(sortedNums, 3, 7)
	for len(sortedNums) < 30000 {
		sortedNums = append(sortedNums, 1000)
	}
	assert.Equal(t, []int{15000, 15001}, twoSum(sortedNums, 10))

	// 977, 283: 10^4 numbers
	nums = randomInts(r, 10000, -10000, 10000)
	sort.Ints(nums)
	squares := make([]int, len(nums))
	for i, v := range nums {
		squares[i] = v * v
	}
	sort.Ints(squares)
	assert.Equal(t, squares, sortedSquares(nums))
	nums = randomInts(r, 10000, 0, 2)
	nonZero := []int{}
	for _, v := range nums {
		if v != 0 {
			nonZero = append(nonZero, v)
		}
	}
	moveZeroes(nums)
	assert.Equal(t, nonZero, nums[:len(nonZero)])
	assert.Equal(t, make([]int, len(nums)-len(nonZero)), nums[len(nonZero):])

	// 75: 300 colors
	colors := randomInts(r, 300, 0, 2)
	wantColors := slices.Clone(colors)
	sort.Ints(wantColors)
	sortColors(colors)
	assert.Equal(t, wantColors, colors)

	// 408: a 20-letter word
	assert.True(t, validWordAbbreviation("internationalization", "20"))
	assert.True(t, validWordAbbreviation("internationalization", "i18n"))
	assert.True(t, validWordAbbreviation("internationalization", "i19"))
	assert.False(t, validWordAbbreviation("internationalization", "i20")) // 21 letters
}
