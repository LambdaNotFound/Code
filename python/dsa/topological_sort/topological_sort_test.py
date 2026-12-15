"""
Unit tests for topological_sort.py — LeetCode 207 and 210
"""

import random

import pytest

from dsa.topological_sort.topological_sort import Solution


def has_cycle_brute(num_courses: int, prerequisites: list[list[int]]) -> bool:
    """Work out which courses can reach which (Floyd–Warshall closure)."""
    reach = [[False] * num_courses for _ in range(num_courses)]
    for a, b in prerequisites:
        reach[b][a] = True
    for k in range(num_courses):
        for i in range(num_courses):
            if reach[i][k]:
                for j in range(num_courses):
                    if reach[k][j]:
                        reach[i][j] = True
    return any(reach[i][i] for i in range(num_courses))


def assert_valid_order(num_courses: int, prerequisites: list[list[int]], order: list[int]) -> None:
    """order holds every course exactly once, each prerequisite first."""
    assert sorted(order) == list(range(num_courses))
    pos = {course: i for i, course in enumerate(order)}
    for a, b in prerequisites:
        assert pos[b] < pos[a], f"{b} must come before {a}"


def random_prerequisites(rng: random.Random, num_courses: int, count: int,
                         acyclic: bool) -> list[list[int]]:
    """Distinct pairs [a, b] with a != b. When acyclic, every pair points
    forward in a random ranking of the courses, so there is no cycle."""
    rank = list(range(num_courses))
    rng.shuffle(rank)
    seen: set[tuple[int, int]] = set()
    pairs: list[list[int]] = []
    for _ in range(20 * count):
        if len(pairs) == count:
            break
        a, b = rng.randrange(num_courses), rng.randrange(num_courses)
        if a == b or (a, b) in seen or (acyclic and rank[b] > rank[a]):
            continue
        seen.add((a, b))
        pairs.append([a, b])
    return pairs


@pytest.mark.parametrize("num_courses, prerequisites, want", [
    # same cases as Test_canFinish in go/dsa/topological_sort/topological_sort_test.go
    (2, [[1, 0]], True),
    (2, [[1, 0], [0, 1]], False),
    (3, [], True),
    (1, [], True),
    (4, [[1, 0], [2, 1], [3, 2]], True),
    (4, [[0, 1], [1, 0], [2, 3], [3, 2]], False),
    (2, [[0, 0]], False),  # self loop
    # courses 0 -> 1 -> 2 are fine; the cycle 3 -> 4 -> 5 -> 3 hangs off course 2
    (6, [[1, 0], [2, 1], [3, 2], [4, 3], [5, 4], [3, 5]], False),
    # diamond: two routes to course 3, no cycle
    (4, [[1, 0], [2, 0], [3, 1], [3, 2]], True),
], ids=["leetcode_example1", "leetcode_example2", "no_prereqs", "single_course",
        "linear_chain", "two_separate_cycles", "self_loop", "cycle_after_chain", "diamond"])
def test_canFinish(num_courses, prerequisites, want):
    assert Solution().canFinish(num_courses, prerequisites) == want


@pytest.mark.parametrize("num_courses, prerequisites, possible", [
    # same cases as Test_findOrder in go/dsa/topological_sort/topological_sort_test.go
    (2, [[1, 0]], True),
    (4, [[1, 0], [2, 0], [3, 1], [3, 2]], True),
    (1, [], True),
    (3, [], True),
    (2, [[1, 0], [0, 1]], False),
    (6, [[1, 0], [2, 1], [3, 2], [4, 3], [5, 4], [3, 5]], False),
], ids=["leetcode_example1", "leetcode_example2", "leetcode_example3", "no_prereqs",
        "two_cycle", "cycle_after_chain"])
def test_findOrder(num_courses, prerequisites, possible):
    order = Solution().findOrder(num_courses, prerequisites)
    if possible:
        assert_valid_order(num_courses, prerequisites, order)
    else:
        assert order == []


def test_findOrder_chain_unique_order():
    assert Solution().findOrder(4, [[1, 3], [0, 1], [2, 0]]) == [3, 1, 0, 2]


def test_courseSchedule_matches_brute():
    rng = random.Random(1)
    sol = Solution()
    outcomes = {True: 0, False: 0}
    for _ in range(3000):
        n = rng.randint(1, 7)
        prerequisites = random_prerequisites(rng, n, rng.randint(0, n * (n - 1)), rng.random() < 0.5)
        has_cycle = has_cycle_brute(n, prerequisites)
        outcomes[has_cycle] += 1
        assert sol.canFinish(n, prerequisites) == (not has_cycle), (n, prerequisites)
        order = sol.findOrder(n, prerequisites)
        if has_cycle:
            assert order == [], (n, prerequisites)
        else:
            assert_valid_order(n, prerequisites, order)
    # both outcomes must be exercised
    assert min(outcomes.values()) > 500


def test_courseSchedule_large_inputs():
    rng = random.Random(2)
    sol = Solution()

    # 207's limits: 2000 courses, 5000 distinct pairs.
    # A chain through all 2000 courses in random order, plus forward pairs.
    n = 2000
    chain = list(range(n))
    rng.shuffle(chain)
    rank = {c: i for i, c in enumerate(chain)}
    seen = {(chain[i], chain[i - 1]) for i in range(1, n)}
    prerequisites = [[chain[i], chain[i - 1]] for i in range(1, n)]
    while len(prerequisites) < 4999:
        a, b = rng.randrange(n), rng.randrange(n)
        if rank[b] < rank[a] and (a, b) not in seen:
            seen.add((a, b))
            prerequisites.append([a, b])
    assert sol.canFinish(n, prerequisites)
    assert sol.findOrder(n, prerequisites) == chain  # the chain forces the order

    # one back edge, from the chain's last course to its first, closes a cycle
    with_cycle = prerequisites + [[chain[0], chain[-1]]]
    assert not sol.canFinish(n, with_cycle)
    assert sol.findOrder(n, with_cycle) == []

    # 210 allows up to numCourses·(numCourses-1) pairs: every forward pair
    # among 1000 courses in random order is 499,500 pairs.
    dense = 1000
    order = list(range(dense))
    rng.shuffle(order)
    pairs = [[order[j], order[i]] for i in range(dense) for j in range(i + 1, dense)]
    rng.shuffle(pairs)
    assert sol.canFinish(dense, pairs)
    assert sol.findOrder(dense, pairs) == order  # a complete DAG has one order
