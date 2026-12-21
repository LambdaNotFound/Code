package interview

import (
	"slices"
	"sort"
	"sync"
)

/*
Given a list of shopping sessions, where each session is a list of stores
a customer visited, find for each store the list of other stores that
co-occur with it across sessions.

Input:

	records = [
	  ["A", "B", "C"],
	  ["A", "B"],
	  ["B", "C", "D"],
	  ["A", "C"],
	]
	threshold = 2  # minimum co-occurrence count to be "correlated"

Output (for each store, sorted list of correlated stores):

	A: [B, C]     # A+B appears 2x, A+C appears 2x
	B: [A, C]     # B+A appears 2x, B+C appears 2x
	C: [A, B]     # C+A appears 2x, C+B appears 2x
	D: []         # D+anything appears only 1x

follow-up:
1. Top K correlated stores per store instead of threshold <- per store
2. Weighted by session recency — more recent sessions count more: pairWeight[[2]string{a, b}] += weight  // accumulate weighted score
3. Scale — what if there are millions of sessions? (partitioned pair counting, like MapReduce word count but for pairs)
*/

// pairCounts holds how many sessions each pair of stores shares, and every store
// seen, so that a store with no correlated stores still gets a row.
type pairCounts struct {
	pairs  map[[2]string]int // {a, b} with a < b
	stores map[string]bool
}

func newPairCounts() pairCounts {
	return pairCounts{pairs: map[[2]string]int{}, stores: map[string]bool{}}
}

// add counts each pair of stores in the session once, however often the
// customer went back to one of them.
func (c pairCounts) add(session []string) {
	stores := slices.Clone(session)
	slices.Sort(stores)
	stores = slices.Compact(stores)
	for i, a := range stores {
		c.stores[a] = true
		for _, b := range stores[i+1:] {
			c.pairs[[2]string{a, b}]++
		}
	}
}

// correlated lists, for each store, the stores it shares at least threshold
// sessions with, sorted by name.
func (c pairCounts) correlated(threshold int) map[string][]string {
	result := map[string][]string{}
	for store := range c.stores {
		result[store] = []string{}
	}
	for pair, count := range c.pairs {
		if count >= threshold {
			a, b := pair[0], pair[1]
			result[a] = append(result[a], b)
			result[b] = append(result[b], a)
		}
	}
	for store := range result {
		sort.Strings(result[store])
	}
	return result
}

// Time: O(S × K²) where S = sessions, K = avg session size
// Space: O(P) where P = unique pairs
func highCorrelationSellers(records [][]string, threshold int) map[string][]string {
	counts := newPairCounts()
	for _, session := range records {
		counts.add(session)
	}
	return counts.correlated(threshold)
}

func topKCorrelatedSellers(records [][]string, k int) map[string][]string {
	counts := newPairCounts()
	for _, session := range records {
		counts.add(session)
	}

	// build adjacency: store → list of (neighbor, count)
	type neighbor struct {
		store string
		count int
	}
	adj := map[string][]neighbor{}
	for store := range counts.stores {
		adj[store] = []neighbor{}
	}
	for pair, count := range counts.pairs {
		a, b := pair[0], pair[1]
		adj[a] = append(adj[a], neighbor{b, count})
		adj[b] = append(adj[b], neighbor{a, count})
	}

	// for each store, heap-select top K by count
	result := map[string][]string{}
	for store, neighbors := range adj {
		// If K is large and you want O(n log k) instead of O(n log n),
		// swap sort.Slice for a min-heap of size K
		sort.Slice(neighbors, func(i, j int) bool { // sort descending by count, break ties by name
			if neighbors[i].count != neighbors[j].count {
				return neighbors[i].count > neighbors[j].count
			}
			return neighbors[i].store < neighbors[j].store
		})
		top := []string{}
		for i := 0; i < k && i < len(neighbors); i++ {
			top = append(top, neighbors[i].store)
		}
		result[store] = top
	}

	return result
}

// MapReduce
// Sessions too large to store: Stream from Kafka, process in micro-batches
// Historical + recent blend: Lambda architecture: batch job for historical, stream for recent, merge at read time
func scaledCorrelation(sessionsCh <-chan []string, threshold int, numWorkers int) map[string][]string {
	// each worker processes a chunk of sessions
	partialCounts := make([]pairCounts, numWorkers)
	var wg sync.WaitGroup

	for i := 0; i < numWorkers; i++ {
		wg.Add(1)
		go func(workerID int) {
			defer wg.Done()
			local := newPairCounts()
			for session := range sessionsCh {
				local.add(session)
			}
			partialCounts[workerID] = local
		}(i)
	}

	wg.Wait()

	// merge partial counts
	merged := newPairCounts()
	for _, partial := range partialCounts {
		for store := range partial.stores {
			merged.stores[store] = true
		}
		for pair, count := range partial.pairs {
			merged.pairs[pair] += count
		}
	}

	return merged.correlated(threshold)
}
