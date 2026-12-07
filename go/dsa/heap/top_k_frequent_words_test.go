package heap

import (
	"math/rand/v2"
	"sort"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_topKFrequentWords(t *testing.T) {
	tests := []struct {
		name     string
		words    []string
		k        int
		expected []string
	}{
		{
			name:     "leetcode_example1",
			words:    []string{"i", "love", "leetcode", "i", "love", "coding"},
			k:        2,
			expected: []string{"i", "love"},
		},
		{
			name:     "leetcode_example2",
			words:    []string{"the", "day", "is", "sunny", "the", "the", "the", "sunny", "is", "is"},
			k:        4,
			expected: []string{"the", "is", "sunny", "day"},
		},
		{
			name:     "single_word",
			words:    []string{"a"},
			k:        1,
			expected: []string{"a"},
		},
		{
			name:     "k_equals_1_clear_winner",
			words:    []string{"apple", "banana", "apple", "apple"},
			k:        1,
			expected: []string{"apple"},
		},
		{
			name:     "lex_tiebreak",
			words:    []string{"a", "b", "c", "a", "b", "c"},
			k:        2,
			expected: []string{"a", "b"},
		},
		{
			name:     "all_unique",
			words:    []string{"z", "m", "a"},
			k:        3,
			expected: []string{"a", "m", "z"},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			result := topKFrequentWords(tt.words, tt.k)
			assert.Equal(t, tt.expected, result)
		})
	}
}

func Test_topKFrequentWords_matchesSorting(t *testing.T) {
	r := rand.New(rand.NewPCG(692, 0))
	vocabulary := []string{"a", "b", "ab", "ba", "c"}
	for trial := 0; trial < 200; trial++ {
		words := make([]string, 1+r.IntN(15))
		for i := range words {
			words[i] = vocabulary[r.IntN(len(vocabulary))]
		}
		count := map[string]int{}
		for _, w := range words {
			count[w]++
		}
		var distinct []string
		for w := range count {
			distinct = append(distinct, w)
		}
		sort.Slice(distinct, func(i, j int) bool {
			if count[distinct[i]] != count[distinct[j]] {
				return count[distinct[i]] > count[distinct[j]]
			}
			return distinct[i] < distinct[j]
		})
		k := 1 + r.IntN(len(distinct))
		assert.Equal(t, distinct[:k], topKFrequentWords(words, k), "%v k=%d", words, k)
	}
}
