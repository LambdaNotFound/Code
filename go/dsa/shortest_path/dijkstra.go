package shortestpath

import (
	"container/heap"
	"math"
)

/**
 * Dijkstra: shortest distances from src when no edge weight is negative
 *
 * Pop the closest node not yet settled; its distance is final, because any
 * other route to it leaves the settled nodes through a node at least as
 * far away. Lazy deletion: push a node again each time its distance
 * improves, and skip a popped entry that costs more than dist[node].
 *
 * Other path costs work too, as long as extending a path never improves it:
 *    min-heap on the largest step along the path: 1631, 778
 *    max-heap on the smallest value along the path: 1102 (premium)
 *    max-heap on a product of probabilities: 1514
 *
 * Time: O(E log E), at most one push per edge
 * Space: O(V + E) for dist and the heap
 */
func dijkstra(graph [][][2]int, src int) []int {
	n := len(graph)
	dist := make([]int, n)
	for i := range dist {
		dist[i] = math.MaxInt
	}
	dist[src] = 0

	type state struct {
		cost, node int
	}

	// minHeap: [cost, node]
	h := &Heap[state]{
		less: func(a, b state) bool {
			return a.cost < b.cost
		},
	}
	heap.Push(h, state{0, src})

	for h.Len() > 0 {
		cur := heap.Pop(h).(state)
		cost, node := cur.cost, cur.node

		// stale: dist[node] improved after this entry was pushed
		if cost > dist[node] {
			continue
		}

		for _, edge := range graph[node] {
			nei, weight := edge[0], edge[1]
			newCost := dist[node] + weight

			if newCost < dist[nei] { // push only an improvement
				dist[nei] = newCost
				heap.Push(h, state{newCost, nei})
			}
		}
	}
	return dist
}

/**
 * 787. Cheapest Flights Within K Stops
 *
 * Find the cheapest price from src to dst with at most k stops, or -1.
 *
 * Dijkstra on (cost, city, stops): the heap pops the cheapest route first,
 * so the first time dst pops, its cost is the answer. A city popped again
 * with no fewer stops than before is skipped: the earlier route cost no
 * more and has at least as many flights left. Without that skip, routes
 * that tie are all expanded, and the work doubles with each layer of a
 * graph like 0 → {1,2} → {3,4} → ... → dst.
 *
 * Time: O(K·E·log(K·E)): a city is expanded at most K+1 times, with
 *     fewer stops each time, and each expansion pushes one state per flight
 * Space: O(N + K·E) for the graph, minStops and the heap
 */
func findCheapestPrice(n int, flights [][]int, src int, dst int, k int) int {
	graph := make([][][2]int, n)
	for _, flight := range flights {
		from, to, price := flight[0], flight[1], flight[2]
		graph[from] = append(graph[from], [2]int{to, price})
	}

	// stops counts the flights taken so far: k stops allow k+1 flights
	type state struct{ cost, node, stops int }

	h := &Heap[state]{
		less: func(a, b state) bool {
			return a.cost < b.cost
		},
	}
	heap.Push(h, state{0, src, 0})

	// minStops[node] = fewest stops of any route expanded from node so far
	minStops := make([]int, n)
	for i := range minStops {
		minStops[i] = math.MaxInt
	}

	for h.Len() > 0 {
		cur := heap.Pop(h).(state)

		if cur.node == dst {
			return cur.cost
		}

		// out of flights, or a route no dearer had no more stops
		if cur.stops > k || cur.stops >= minStops[cur.node] {
			continue
		}
		minStops[cur.node] = cur.stops

		for _, nei := range graph[cur.node] {
			nextNode, nextPrice := nei[0], nei[1]
			newPrice, newStops := cur.cost+nextPrice, cur.stops+1

			if newStops < minStops[nextNode] {
				heap.Push(h, state{
					cost:  newPrice,
					node:  nextNode,
					stops: newStops,
				})
			}
		}
	}
	return -1
}

/**
 * 743. Network Delay Time
 *
 * Given a network of n nodes (1-indexed) and directed weighted edges in
 * `times` ([src, dst, weight]), find the minimum time for a signal sent
 * from node k to reach ALL nodes. Return -1 if any node is unreachable.
 *
 * Time:
 *   build adjList:    O(E)
 *   heap operations:  each edge can trigger at most one push → at most E items in heap
 *   each push/pop:    O(log E)
 *   ─────────────────────────────────────────
 *   total:            O(E log E)
 *
 *
 * Space:
 *   dist array:    O(V)
 *   adjList:       O(V + E)
 *   heap:          O(E)   — at most E entries
 *   ─────────────────────────────────────────
 *   total:         O(V + E)
 */
func networkDelayTime(times [][]int, n int, k int) int {
	dist := make([]int, n+1)
	for i := range dist {
		dist[i] = math.MaxInt
	}
	dist[k] = 0

	adjList := make([][][2]int, n+1)
	for _, time := range times {
		src, dst, weight := time[0], time[1], time[2]
		adjList[src] = append(adjList[src], [2]int{dst, weight})
	}

	type state struct{ node, cost int }
	minHeap := &Heap[state]{
		less: func(a, b state) bool { return a.cost < b.cost },
	}
	heap.Push(minHeap, state{k, 0})

	for minHeap.Len() > 0 {
		top := heap.Pop(minHeap).(state)

		if top.cost > dist[top.node] {
			continue
		}

		for _, edge := range adjList[top.node] {
			nei, weight := edge[0], edge[1]
			newCost := top.cost + weight

			if newCost < dist[nei] {
				dist[nei] = newCost
				heap.Push(minHeap, state{nei, newCost})
			}
		}
	}

	res := 0
	for _, d := range dist[1:] {
		if d == math.MaxInt {
			return -1
		}
		res = max(res, d)
	}
	return res
}

/**
 * 1631. Path With Minimum Effort
 *
 * A route's effort is the maximum absolute difference in heights between
 * two consecutive cells of the route. Find the least effort from the
 * top-left cell to the bottom-right one.
 *
 * Dijkstra where a path costs its largest step, not the sum of its steps:
 * a step never lowers that cost, so a cell's first pop is final.
 * dist[r][c] holds the least effort found so far to reach each cell.
 *
 * Time: O(mn log(mn)), at most four pushes per cell
 * Space: O(mn)
 */
func minimumEffortPath(heights [][]int) int {
	m, n := len(heights), len(heights[0])
	dist := make([][]int, m)
	for i := range dist {
		dist[i] = make([]int, n)

		for j := range dist[i] {
			dist[i][j] = math.MaxInt
		}
	}
	dist[0][0] = 0

	type state struct{ row, col, cost int }
	minHeap := &Heap[state]{
		less: func(a, b state) bool {
			return a.cost < b.cost
		},
	}
	heap.Push(minHeap, state{0, 0, 0})

	abs := func(a int) int {
		if a < 0 {
			return -a
		}
		return a
	}
	dirs := [][2]int{{0, 1}, {1, 0}, {-1, 0}, {0, -1}}
	for minHeap.Len() > 0 {
		cur := heap.Pop(minHeap).(state)
		row, col := cur.row, cur.col

		if cur.cost > dist[cur.row][cur.col] {
			continue
		}

		for _, dir := range dirs {
			r, c := row+dir[0], col+dir[1]
			if r < 0 || c < 0 || r >= m || c >= n {
				continue
			}

			newCost := max(cur.cost, abs(heights[r][c]-heights[row][col]))
			if newCost < dist[r][c] {
				dist[r][c] = newCost
				heap.Push(minHeap, state{r, c, newCost})
			}
		}
	}

	return dist[m-1][n-1]
}

/**
 * 1514. Path with Maximum Probability
 *
 * Find the path from start_node to end_node in an undirected graph whose
 * edges each succeed with a given probability, maximizing the product of
 * those probabilities; return 0 if there is no path.
 *
 * Dijkstra with a max-heap: multiplying by a probability never raises it,
 * so a node's first pop is final, just as a distance is with non-negative
 * weights. Record a node's probability when it is pushed and push only a
 * strict improvement, so routes that tie are never expanded twice.
 *
 * Time: O(E log E), at most one push per edge direction
 * Space: O(V + E)
 */
func maxProbability(n int, edges [][]int, succProb []float64, start_node int, end_node int) float64 {
	type edge struct {
		node int
		prob float64
	}
	graph := make([][]edge, n)
	for i, e := range edges {
		v1, v2 := e[0], e[1]
		graph[v1] = append(graph[v1], edge{v2, succProb[i]})
		graph[v2] = append(graph[v2], edge{v1, succProb[i]})
	}

	prob := make([]float64, n)
	prob[start_node] = 1

	type state struct {
		node int
		prob float64
	}
	maxHeap := &Heap[state]{
		less: func(a, b state) bool {
			return a.prob > b.prob
		},
	}
	heap.Push(maxHeap, state{node: start_node, prob: 1})

	for maxHeap.Len() > 0 {
		cur := heap.Pop(maxHeap).(state)

		// stale: prob[cur.node] improved after this entry was pushed
		if cur.prob < prob[cur.node] {
			continue
		}

		for _, e := range graph[cur.node] {
			if newProb := cur.prob * e.prob; newProb > prob[e.node] {
				prob[e.node] = newProb
				heap.Push(maxHeap, state{node: e.node, prob: newProb})
			}
		}
	}

	return prob[end_node]
}

/**
 * 505. The Maze II
 *
 * A ball rolls in a maze until it hits a wall. Find the minimum distance
 * from start to destination, or -1 if unreachable.
 *
 * Dijkstra over the cells where the ball can stop: each roll is an edge
 * whose weight is the number of cells it crosses.
 *
 * Time: O(mn·(m+n+log(mn))): each cell is expanded once, its four rolls
 *     cross up to m+n cells, and it pushes up to four entries
 * Space: O(mn)
 */
func shortestDistance(maze [][]int, start []int, destination []int) int {
	rows, cols := len(maze), len(maze[0])
	dist := make([][]int, rows)
	for i := range dist {
		dist[i] = make([]int, cols)
		for j := range dist[i] {
			dist[i][j] = math.MaxInt
		}
	}
	dist[start[0]][start[1]] = 0

	type state struct{ dist, r, c int }
	h := &Heap[state]{less: func(a, b state) bool { return a.dist < b.dist }}
	heap.Push(h, state{0, start[0], start[1]})

	dirs := [][2]int{{0, 1}, {0, -1}, {1, 0}, {-1, 0}}
	for h.Len() > 0 {
		cur := heap.Pop(h).(state)
		r, c, d := cur.r, cur.c, cur.dist
		if d > dist[r][c] {
			continue
		}
		for _, dir := range dirs {
			nr, nc, steps := r, c, 0
			for nr+dir[0] >= 0 && nr+dir[0] < rows && nc+dir[1] >= 0 && nc+dir[1] < cols && maze[nr+dir[0]][nc+dir[1]] == 0 {
				nr += dir[0]
				nc += dir[1]
				steps++
			}
			if nd := d + steps; nd < dist[nr][nc] {
				dist[nr][nc] = nd
				heap.Push(h, state{nd, nr, nc})
			}
		}
	}

	if dist[destination[0]][destination[1]] == math.MaxInt {
		return -1
	}
	return dist[destination[0]][destination[1]]
}

/**
 * 499. The Maze III
 *
 * Same rolling mechanic as Maze II, but the ball falls into a hole when it
 * passes through or lands on it. Return the lexicographically smallest path
 * string ('d','l','r','u') with minimum total distance, or "impossible".
 *
 * Dijkstra on (distance, path) pairs, comparing distance first, then the
 * path string. Two routes reaching a cell at the same distance can't have
 * one path a prefix of the other, since every roll crosses at least one
 * cell. So appending the same rolls to both keeps their order, and
 * keeping only the best pair per cell is safe.
 *
 * Time: O(mn·(m+n) + mn·log(mn)·L), L the length of the longest path
 *     string compared
 * Space: O(mn·L) for the stored paths
 */
func findShortestWay(maze [][]int, ball []int, hole []int) string {
	rows, cols := len(maze), len(maze[0])

	bestDist := make([][]int, rows)
	bestPath := make([][]string, rows)
	for i := range bestDist {
		bestDist[i] = make([]int, cols)
		bestPath[i] = make([]string, cols)
		for j := range bestDist[i] {
			bestDist[i][j] = math.MaxInt
		}
	}
	bestDist[ball[0]][ball[1]] = 0

	type state struct {
		dist int
		path string
		r, c int
	}
	h := &Heap[state]{less: func(a, b state) bool {
		if a.dist != b.dist {
			return a.dist < b.dist
		}
		return a.path < b.path
	}}
	heap.Push(h, state{0, "", ball[0], ball[1]})

	dirs := []struct {
		dr, dc int
		ch     string
	}{{-1, 0, "u"}, {0, -1, "l"}, {0, 1, "r"}, {1, 0, "d"}}

	for h.Len() > 0 {
		cur := heap.Pop(h).(state)
		r, c, d, p := cur.r, cur.c, cur.dist, cur.path
		if d > bestDist[r][c] || (d == bestDist[r][c] && p > bestPath[r][c]) {
			continue
		}
		if r == hole[0] && c == hole[1] {
			return p
		}
		for _, dir := range dirs {
			nr, nc, steps := r, c, 0
			for {
				nextR, nextC := nr+dir.dr, nc+dir.dc
				if nextR < 0 || nextR >= rows || nextC < 0 || nextC >= cols || maze[nextR][nextC] == 1 {
					break
				}
				nr, nc = nextR, nextC
				steps++
				if nr == hole[0] && nc == hole[1] {
					break
				}
			}
			if steps == 0 {
				continue
			}
			nd := d + steps
			np := p + dir.ch
			if nd < bestDist[nr][nc] || (nd == bestDist[nr][nc] && np < bestPath[nr][nc]) {
				bestDist[nr][nc] = nd
				bestPath[nr][nc] = np
				heap.Push(h, state{nd, np, nr, nc})
			}
		}
	}
	return "impossible"
}
