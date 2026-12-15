package topologicalsort

/**
 * Adjacency List + Topological Sort | DAGs and topo sort
 *
 * in-degree map + adjacent map + BFS search
 *
 *    indegree := make(map[int][]int) => make(map[int]int)
 *    adjacent := make(map[int][]int)
 *    count := 0
 *
 *    for _,  prerequisite := range  prerequisites {
 *        src, dst :=  prerequisite[1], prerequisite[0]
 *
 *        indegree[dst] = append(indegree[dst], src) => indegree[dst] += 1
 *        adjacent[src] = append(adjacent[src], dst)
 *    }
 *
 * Time Complexity: O(V + E)
 * Space Complexity: O(V + E)
 */

/**
 * 207. Course Schedule
 *
 * There are numCourses courses labelled 0 to numCourses - 1, and
 * prerequisites[i] = [a, b] means course b must be taken before course a.
 * Return true if you can finish all courses. Otherwise, return false.
 *
 * Kahn's algorithm: add an edge b -> a for each pair and count each
 * course's unmet prerequisites (its indegree). Take any course with none
 * left; each course it unlocks loses one. A course on a cycle never gets
 * to zero, so every course gets taken exactly when there is no cycle.
 *
 * Time: O(V + E), V = numCourses, E = len(prerequisites)
 * Space: O(V + E)
 */
func canFinish(numCourses int, prerequisites [][]int) bool {
	indegree := make([]int, numCourses)
	adjList := make([][]int, numCourses)
	for _, prereq := range prerequisites {
		prereqCourse, course := prereq[1], prereq[0]
		indegree[course]++
		adjList[prereqCourse] = append(adjList[prereqCourse], course)
	}

	queue := []int{}
	for i := range indegree {
		if indegree[i] == 0 {
			queue = append(queue, i)
		}
	}

	taken := 0
	for len(queue) > 0 {
		course := queue[0]
		queue = queue[1:]
		taken++
		for _, nextCourse := range adjList[course] {
			indegree[nextCourse]--
			if indegree[nextCourse] == 0 {
				queue = append(queue, nextCourse)
			}
		}
	}

	return taken == numCourses
}

/**
 * 210. Course Schedule II
 *
 * Same input as 207. Return an order in which to take every course, or an
 * empty array if there is none. Any valid order is accepted.
 *
 * Kahn's algorithm as in 207, recording courses as they are taken: a
 * course enters the queue only once all its prerequisites are taken. If a
 * cycle leaves some course untaken, no order exists.
 *
 * Time: O(V + E)
 *     Building indegree and adjList: O(E)
 *     Seeding the queue: O(V)
 *     BFS: each course dequeued once O(V), each edge traversed once O(E)
 *
 * Space: O(V + E)
 *     adjList: O(V + E) — V sublists with E total entries
 *     indegree, queue, order: O(V) each
 */
func findOrder(numCourses int, prerequisites [][]int) []int {
	indegree := make([]int, numCourses)
	adjList := make([][]int, numCourses)
	for _, prereq := range prerequisites {
		prereqCourse, course := prereq[1], prereq[0]
		indegree[course]++
		adjList[prereqCourse] = append(adjList[prereqCourse], course)
	}

	queue := []int{}
	for i := range indegree {
		if indegree[i] == 0 {
			queue = append(queue, i)
		}
	}

	order := []int{}
	for len(queue) > 0 {
		course := queue[0]
		queue = queue[1:]
		order = append(order, course)
		for _, nextCourse := range adjList[course] {
			indegree[nextCourse]--
			if indegree[nextCourse] == 0 {
				queue = append(queue, nextCourse)
			}
		}
	}

	if len(order) != numCourses {
		return []int{}
	}

	return order
}
