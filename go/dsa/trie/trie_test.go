package trie

import (
	"math/rand"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_Trie(t *testing.T) {
	t.Run("leetcode_example", func(t *testing.T) {
		trie := NewTrie()
		trie.Insert("apple")
		assert.True(t, trie.Search("apple"))
		assert.False(t, trie.Search("app"))
		assert.True(t, trie.StartsWith("app"))
		trie.Insert("app")
		assert.True(t, trie.Search("app"))
	})

	t.Run("empty_trie_search", func(t *testing.T) {
		trie := NewTrie()
		assert.False(t, trie.Search("anything"))
		assert.False(t, trie.StartsWith("a"))
	})

	t.Run("single_char_word", func(t *testing.T) {
		trie := NewTrie()
		trie.Insert("a")
		assert.True(t, trie.Search("a"))
		assert.False(t, trie.Search("ab"))
		assert.True(t, trie.StartsWith("a"))
		assert.False(t, trie.StartsWith("b"))
	})

	t.Run("prefix_not_word", func(t *testing.T) {
		trie := NewTrie()
		trie.Insert("hello")
		assert.False(t, trie.Search("hell"))
		assert.True(t, trie.StartsWith("hell"))
		assert.True(t, trie.StartsWith("hello"))
		assert.False(t, trie.StartsWith("hellop"))
	})

	t.Run("multiple_words_common_prefix", func(t *testing.T) {
		trie := NewTrie()
		trie.Insert("car")
		trie.Insert("card")
		trie.Insert("care")
		trie.Insert("careful")
		assert.True(t, trie.Search("car"))
		assert.True(t, trie.Search("card"))
		assert.True(t, trie.Search("care"))
		assert.True(t, trie.Search("careful"))
		assert.False(t, trie.Search("ca"))
		assert.False(t, trie.Search("cares"))
		assert.True(t, trie.StartsWith("car"))
		assert.True(t, trie.StartsWith("care"))
		assert.False(t, trie.StartsWith("cards"))
	})

	t.Run("no_false_prefix_match", func(t *testing.T) {
		trie := NewTrie()
		trie.Insert("abc")
		assert.False(t, trie.Search("ab"))
		assert.False(t, trie.Search("a"))
		assert.False(t, trie.Search("abcd"))
		assert.True(t, trie.StartsWith("a"))
		assert.True(t, trie.StartsWith("ab"))
		assert.True(t, trie.StartsWith("abc"))
		assert.False(t, trie.StartsWith("abcd"))
	})

	t.Run("duplicate_insert", func(t *testing.T) {
		trie := NewTrie()
		trie.Insert("word")
		trie.Insert("word")
		assert.True(t, trie.Search("word"))
	})
}

func Test_WordDictionary(t *testing.T) {
	t.Run("leetcode_example", func(t *testing.T) {
		wd := ConstructorWordDictionary()
		wd.AddWord("bad")
		wd.AddWord("dad")
		wd.AddWord("mad")
		assert.False(t, wd.Search("pad"))
		assert.True(t, wd.Search("bad"))
		assert.True(t, wd.Search(".ad"))
		assert.True(t, wd.Search("b.."))
	})

	t.Run("exact_match", func(t *testing.T) {
		wd := ConstructorWordDictionary()
		wd.AddWord("word")
		assert.True(t, wd.Search("word"))
		assert.False(t, wd.Search("ward"))
		assert.False(t, wd.Search("wor"))
		assert.False(t, wd.Search("words"))
	})

	t.Run("single_wildcard", func(t *testing.T) {
		wd := ConstructorWordDictionary()
		wd.AddWord("bad")
		wd.AddWord("dad")
		wd.AddWord("mad")
		assert.True(t, wd.Search(".ad"))  // matches bad, dad, mad
		assert.True(t, wd.Search("b.."))  // matches bad
		assert.False(t, wd.Search("p..")) // no word starting with p
		assert.False(t, wd.Search("ba"))  // too short
	})

	t.Run("all_wildcards", func(t *testing.T) {
		wd := ConstructorWordDictionary()
		wd.AddWord("cat")
		assert.True(t, wd.Search("..."))
		assert.False(t, wd.Search(".."))
		assert.False(t, wd.Search("...."))
	})

	t.Run("wildcard_at_end", func(t *testing.T) {
		wd := ConstructorWordDictionary()
		wd.AddWord("abc")
		wd.AddWord("abd")
		assert.True(t, wd.Search("ab."))
		assert.False(t, wd.Search("ab"))
		assert.False(t, wd.Search("ab.."))
	})

	t.Run("empty_dictionary", func(t *testing.T) {
		wd := ConstructorWordDictionary()
		assert.False(t, wd.Search("a"))
		assert.False(t, wd.Search("."))
	})

	t.Run("multiple_wildcards", func(t *testing.T) {
		wd := ConstructorWordDictionary()
		wd.AddWord("hello")
		assert.True(t, wd.Search("h...."))
		assert.True(t, wd.Search(".e..."))
		assert.True(t, wd.Search("....o"))
		assert.True(t, wd.Search("....."))
		assert.False(t, wd.Search("h..."))   // too short
		assert.False(t, wd.Search("h.....")) // too long
	})
}

// randomWord returns lo..hi letters drawn from alphabet.
func randomWord(r *rand.Rand, alphabet string, lo, hi int) string {
	b := make([]byte, lo+r.Intn(hi-lo+1))
	for i := range b {
		b[i] = alphabet[r.Intn(len(alphabet))]
	}
	return string(b)
}

// matchesBrute reports whether pattern, where '.' matches any letter,
// matches some word in words.
func matchesBrute(words []string, pattern string) bool {
	for _, w := range words {
		if len(w) != len(pattern) {
			continue
		}
		ok := true
		for i := 0; i < len(w) && ok; i++ {
			ok = pattern[i] == '.' || pattern[i] == w[i]
		}
		if ok {
			return true
		}
	}
	return false
}

// withDots replaces up to two letters of word with '.'.
func withDots(r *rand.Rand, word string) string {
	b := []byte(word)
	for k := r.Intn(3); k > 0; k-- {
		b[r.Intn(len(b))] = '.'
	}
	return string(b)
}

func Test_Trie_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	for iter := 0; iter < 2000; iter++ {
		trie := NewTrie()
		inserted := []string{}
		for op := 0; op < 30; op++ {
			w := randomWord(r, "abc", 1, 5)
			switch r.Intn(3) {
			case 0:
				trie.Insert(w)
				inserted = append(inserted, w)
			case 1:
				if !assert.Equal(t, matchesBrute(inserted, w), trie.Search(w), "Search(%q) after %q", w, inserted) {
					return
				}
			case 2:
				want := false
				for _, word := range inserted {
					want = want || strings.HasPrefix(word, w)
				}
				if !assert.Equal(t, want, trie.StartsWith(w), "StartsWith(%q) after %q", w, inserted) {
					return
				}
			}
		}
	}
}

func Test_WordDictionary_matchesBrute(t *testing.T) {
	r := rand.New(rand.NewSource(2))
	for iter := 0; iter < 2000; iter++ {
		wd := ConstructorWordDictionary()
		added := []string{}
		for op := 0; op < 30; op++ {
			w := randomWord(r, "abc", 1, 5)
			if r.Intn(2) == 0 {
				wd.AddWord(w)
				added = append(added, w)
				continue
			}
			pattern := withDots(r, w)
			if !assert.Equal(t, matchesBrute(added, pattern), wd.Search(pattern), "Search(%q) after %q", pattern, added) {
				return
			}
		}
	}
}

func Test_Trie_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(3))

	// LeetCode's limits: words and prefixes up to 2000 letters
	trie := NewTrie()
	inserted := map[string]bool{}
	long := make([]string, 10)
	for i := range long {
		long[i] = randomWord(r, "ab", 2000, 2000)
		trie.Insert(long[i])
		inserted[long[i]] = true
	}
	for _, w := range long {
		assert.True(t, trie.Search(w))
		assert.False(t, trie.Search(w[:1999]))
		assert.True(t, trie.StartsWith(w[:1999]))
		flipped := w[:1999] + map[byte]string{'a': "b", 'b': "a"}[w[1999]]
		assert.Equal(t, inserted[flipped], trie.Search(flipped))
	}

	// and 3·10⁴ calls: 10⁴ of each, against sets of words and prefixes
	trie = NewTrie()
	words, prefixes := map[string]bool{}, map[string]bool{}
	for i := 0; i < 10000; i++ {
		w := randomWord(r, "abc", 1, 10)
		trie.Insert(w)
		words[w] = true
		for k := 1; k <= len(w); k++ {
			prefixes[w[:k]] = true
		}
	}
	for i := 0; i < 10000; i++ {
		w := randomWord(r, "abc", 1, 10)
		if !assert.Equal(t, words[w], trie.Search(w), w) ||
			!assert.Equal(t, prefixes[w], trie.StartsWith(w), w) {
			return
		}
	}
}

func Test_WordDictionary_largeInputs(t *testing.T) {
	r := rand.New(rand.NewSource(4))

	// LeetCode's limits: words up to 25 letters, at most 2 dots, 10⁴ calls
	wd := ConstructorWordDictionary()
	added := map[string]bool{}
	list := []string{}
	for i := 0; i < 5000; i++ {
		w := randomWord(r, "abc", 25, 25)
		wd.AddWord(w)
		added[w] = true
		list = append(list, w)
	}
	// oracle: try every letter at each dot and look the word up
	var expand func(pattern []byte, i int) bool
	expand = func(pattern []byte, i int) bool {
		if i == len(pattern) {
			return added[string(pattern)]
		}
		if pattern[i] != '.' {
			return expand(pattern, i+1)
		}
		defer func() { pattern[i] = '.' }()
		for c := byte('a'); c <= 'z'; c++ {
			pattern[i] = c
			if expand(pattern, i+1) {
				return true
			}
		}
		return false
	}
	found := 0
	for i := 0; i < 5000; i++ {
		w := randomWord(r, "abc", 25, 25)
		if i%2 == 0 {
			w = list[r.Intn(len(list))] // half the queries come from added words
		}
		pattern := withDots(r, w)
		want := expand([]byte(pattern), 0)
		if want {
			found++
		}
		if !assert.Equal(t, want, wd.Search(pattern), pattern) {
			return
		}
	}
	assert.Greater(t, found, 2000)
}
