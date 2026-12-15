package trie

/**
 * Prefix trie        dictionary of words    autocomplete, prefix queries, word lookup
 * Aho-Corasick       set of patterns        find many patterns in one text pass
 * Suffix tree/trie   the text itself        substring queries, repeats, LCS
 */

/**
 * 208. Implement Trie (Prefix Tree)
 *
 * Implement a trie with insert(word), search(word), which says whether
 * word was inserted, and startsWith(prefix), which says whether any
 * inserted word starts with prefix.
 *
 * Each node maps a letter to the child for that letter and marks whether
 * a word ends there. All three methods walk down from the root a letter
 * at a time: insert creates missing children, search and startsWith stop
 * at the first missing one. search also needs the end-of-word mark at
 * the last node; startsWith needs only the path.
 *
 * Time: O(L) per call, L = len(word)
 * Space: O(total letters inserted)
 */
type Trie struct {
	nodes     map[rune]*Trie
	endOfWord bool
}

func NewTrie() *Trie {
	return &Trie{nodes: make(map[rune]*Trie)}
}

func (t *Trie) Insert(word string) {
	for _, c := range word {
		if _, found := t.nodes[c]; !found {
			node := NewTrie()
			t.nodes[c] = node
		}
		t = t.nodes[c]
	}
	t.endOfWord = true
}

func (t *Trie) Search(word string) bool {
	for _, c := range word {
		if _, found := t.nodes[c]; !found {
			return false
		}
		t = t.nodes[c]
	}
	return t.endOfWord
}

func (t *Trie) StartsWith(prefix string) bool {
	for _, c := range prefix {
		if _, found := t.nodes[c]; !found {
			return false
		}
		t = t.nodes[c]
	}
	return true
}

/**
 * 211. Design Add and Search Words Data Structure
 *
 * bool search(word) Returns true if there is any string in the data structure that matches word or false otherwise.
 * word may contain dots '.' where dots can be matched with any letter.
 *
 * A trie as in 208. A letter follows its one child; a '.' tries the rest
 * of the pattern from every child, recursively, and matches if any does.
 *
 * Time: addWord O(L); search O(L) without dots, O(26^d · L) with d dots
 * (LeetCode allows at most 2)
 * Space: O(total letters added)
 */
type WordDictionary struct {
	nodes     map[rune]*WordDictionary
	endOfWord bool
}

func ConstructorWordDictionary() *WordDictionary {
	return &WordDictionary{nodes: make(map[rune]*WordDictionary)}
}

func (this *WordDictionary) AddWord(word string) {
	for _, c := range word {
		if _, found := this.nodes[c]; !found {
			this.nodes[c] = ConstructorWordDictionary()
		}
		this = this.nodes[c]
	}
	this.endOfWord = true
}

func (this *WordDictionary) Search(word string) bool {
	for i, c := range word {
		if c == '.' {
			// wildcard — explore ALL children recursively
			for _, child := range this.nodes {
				if child.Search(word[i+1:]) {
					return true
				}
			}
			return false // no child led to a match
		}

		// regular character — follow single path
		if _, found := this.nodes[c]; !found {
			return false
		}
		this = this.nodes[c]
	}

	return this.endOfWord
}
