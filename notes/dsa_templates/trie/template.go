// Package trie holds prefix trees: one node per prefix, children indexed by
// the next letter, so every operation costs the key's length, not the
// number of keys. A binary trie over bits answers XOR queries the same way.
// Lines marked SLOT change from problem to problem.
package trie

// Trie stores lowercase words. The zero value is an empty trie.
type Trie struct {
	children [26]*Trie // SLOT: a map[rune]*Trie for a large alphabet
	end      bool      // a word ends at this node
	pass     int       // words inserted through this node, duplicates included
}

// Insert adds word. O(len(word)).
func (t *Trie) Insert(word string) {
	node := t
	node.pass++
	for i := range len(word) {
		c := word[i] - 'a'
		if node.children[c] == nil {
			node.children[c] = &Trie{}
		}
		node = node.children[c]
		node.pass++
	}
	node.end = true
}

// find returns the node for prefix, or nil if no word starts with it.
func (t *Trie) find(prefix string) *Trie {
	node := t
	for i := 0; i < len(prefix) && node != nil; i++ {
		node = node.children[prefix[i]-'a']
	}
	return node
}

// Search reports whether word was inserted. 208.
func (t *Trie) Search(word string) bool {
	node := t.find(word)
	return node != nil && node.end
}

// StartsWith reports whether any inserted word starts with prefix. 208.
func (t *Trie) StartsWith(prefix string) bool {
	return t.find(prefix) != nil
}

// CountPrefix returns how many inserted words start with prefix. 1804, 2416.
func (t *Trie) CountPrefix(prefix string) int {
	if node := t.find(prefix); node != nil {
		return node.pass
	}
	return 0
}

// Match reports whether some inserted word matches pattern, where '.'
// matches any one letter. A literal letter follows one child; '.' tries
// them all, so the worst case is 26^dots paths. 211.
func (t *Trie) Match(pattern string) bool {
	var match func(node *Trie, i int) bool
	match = func(node *Trie, i int) bool {
		if i == len(pattern) {
			return node.end
		}
		if pattern[i] != '.' { // SLOT: what a wildcard may match
			child := node.children[pattern[i]-'a']
			return child != nil && match(child, i+1)
		}
		for _, child := range node.children {
			if child != nil && match(child, i+1) {
				return true
			}
		}
		return false
	}
	return match(t, 0)
}

// FindWords returns the words that can be traced on the board through
// adjacent cells, each cell used once per word. One trie of all words lets
// a single DFS from each cell search for every word at once, and stop as
// soon as the path is no word's prefix. A found word is cleared so it is
// reported once. 212, 79 (one word: no trie needed).
func FindWords(board [][]byte, words []string) []string {
	type node struct {
		next [26]*node
		word string // set on the node where a word ends
	}
	root := &node{}
	for _, w := range words {
		n := root
		for i := range len(w) {
			c := w[i] - 'a'
			if n.next[c] == nil {
				n.next[c] = &node{}
			}
			n = n.next[c]
		}
		n.word = w
	}
	rows, cols := len(board), len(board[0])
	var found []string
	var dfs func(r, c int, parent *node)
	dfs = func(r, c int, parent *node) {
		ch := board[r][c]
		n := parent.next[ch-'a']
		if n == nil {
			return // no word continues this way
		}
		if n.word != "" {
			found = append(found, n.word)
			n.word = ""
		}
		board[r][c] = '#' // in use on this path
		for _, d := range [4][2]int{{0, 1}, {1, 0}, {0, -1}, {-1, 0}} {
			nr, nc := r+d[0], c+d[1]
			if nr >= 0 && nr < rows && nc >= 0 && nc < cols && board[nr][nc] != '#' {
				dfs(nr, nc, n)
			}
		}
		board[r][c] = ch
	}
	for r := range rows {
		for c := range cols {
			dfs(r, c, root)
		}
	}
	return found
}

// FindMaximumXOR returns the largest a XOR b over pairs in nums, all
// below 2^31. A binary trie holds each number's bits from the top; to
// maximise XOR with x, take the opposite bit wherever that child exists.
// Inserting x before querying guarantees a path (x XOR x = 0). 421, 1707.
func FindMaximumXOR(nums []int) int {
	type bitNode struct{ next [2]*bitNode }
	const high = 30 // SLOT: the top bit index
	root := &bitNode{}
	best := 0
	for _, x := range nums {
		n := root
		for b := high; b >= 0; b-- {
			bit := x >> b & 1
			if n.next[bit] == nil {
				n.next[bit] = &bitNode{}
			}
			n = n.next[bit]
		}
		n, cur := root, 0
		for b := high; b >= 0; b-- {
			bit := x >> b & 1
			if n.next[bit^1] != nil {
				cur |= 1 << b
				n = n.next[bit^1]
			} else {
				n = n.next[bit]
			}
		}
		best = max(best, cur)
	}
	return best
}
