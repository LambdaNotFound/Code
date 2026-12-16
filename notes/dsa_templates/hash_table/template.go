// Package hashtable holds the hash map and set templates: complement lookup,
// grouping by a canonical key, run detection with a set, and counting with a
// fixed array. Lines marked SLOT change from problem to problem.
package hashtable

// TwoSum returns indices i < j with nums[i]+nums[j] == target. One pass:
// before storing nums[j], look up the complement among the values already
// seen. 1; 219 stores the last index; 1679 and 2006 count complements.
func TwoSum(nums []int, target int) (int, int, bool) {
	seen := make(map[int]int, len(nums)) // value → index
	for j, v := range nums {
		if i, ok := seen[target-v]; ok { // SLOT: what partner to look up
			return i, j, true
		}
		seen[v] = j // after the lookup, so v never pairs with itself
	}
	return 0, 0, false
}

// GroupAnagrams groups words that are anagrams, in first-seen order. Each
// word maps to a canonical key that equal-class words share; Go arrays are
// comparable, so a [26]byte letter count is a valid map key. 49; 249 and
// 1152 use other canonical keys.
func GroupAnagrams(words []string) [][]string {
	index := make(map[[26]byte]int) // key → position in groups
	var groups [][]string
	for _, w := range words {
		var key [26]byte // SLOT: the canonical form
		for i := 0; i < len(w); i++ {
			key[w[i]-'a']++
		}
		i, ok := index[key]
		if !ok {
			i = len(groups)
			index[key] = i
			groups = append(groups, nil)
		}
		groups[i] = append(groups[i], w)
	}
	return groups
}

// LongestConsecutive returns the length of the longest run of consecutive
// integers in O(n). Put everything in a set, then count up only from values
// whose predecessor is absent, so each run is walked once. 128.
func LongestConsecutive(nums []int) int {
	set := make(map[int]struct{}, len(nums))
	for _, v := range nums {
		set[v] = struct{}{}
	}
	best := 0
	for v := range set {
		if _, ok := set[v-1]; ok {
			continue // not the start of a run
		}
		n := 1
		for _, ok := set[v+n]; ok; _, ok = set[v+n] {
			n++
		}
		best = max(best, n)
	}
	return best
}

// CanConstruct reports whether ransom can be built from magazine's letters.
// A fixed [26]int beats a map when the alphabet is small and known. 383,
// 242, 387, 1189.
func CanConstruct(ransom, magazine string) bool {
	var count [26]int
	for i := 0; i < len(magazine); i++ {
		count[magazine[i]-'a']++
	}
	for i := 0; i < len(ransom); i++ {
		c := ransom[i] - 'a'
		if count[c]--; count[c] < 0 { // SLOT: the balance check
			return false
		}
	}
	return true
}
