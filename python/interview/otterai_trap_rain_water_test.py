import os
import random
import sys

import pytest

sys.path.insert(0, os.path.dirname(__file__))
from otterai_trap_rain_water import Solution


def trap_naive(height_map: list[list[int]]) -> int:
    """Relax each cell's water level to a fixpoint: a border cell holds nothing
    above its height, an inner cell's level is the higher of its own height and
    its lowest neighbour's level. O((mn)^2)."""
    m, n = len(height_map), len(height_map[0])
    inf = float("inf")
    level = [
        [height_map[i][j] if i in (0, m - 1) or j in (0, n - 1) else inf for j in range(n)]
        for i in range(m)
    ]
    changed = True
    while changed:
        changed = False
        for i in range(1, m - 1):
            for j in range(1, n - 1):
                low = min(level[i - 1][j], level[i + 1][j], level[i][j - 1], level[i][j + 1])
                nxt = max(height_map[i][j], low)
                if nxt < level[i][j]:
                    level[i][j], changed = nxt, True
    return sum(level[i][j] - height_map[i][j] for i in range(m) for j in range(n))


def random_map(rng: random.Random, m: int, n: int, max_height: int) -> list[list[int]]:
    return [[rng.randint(0, max_height) for _ in range(n)] for _ in range(m)]


@pytest.mark.parametrize(
    "height_map, want",
    [
        pytest.param([[1, 4, 3, 1, 3, 2], [3, 2, 1, 3, 2, 4], [2, 3, 3, 2, 3, 1]], 4, id="leetcode_example_1"),
        pytest.param(
            [[3, 3, 3, 3, 3], [3, 2, 2, 2, 3], [3, 2, 1, 2, 3], [3, 2, 2, 2, 3], [3, 3, 3, 3, 3]],
            10,
            id="leetcode_example_2",
        ),
        pytest.param([[1, 1, 1], [1, 1, 1], [1, 1, 1]], 0, id="flat_surface_no_water"),
        pytest.param([[1, 2, 3, 4, 5]], 0, id="single_row_no_water"),
        pytest.param([[1], [2], [3], [4], [5]], 0, id="single_column_no_water"),
        pytest.param([[5, 5], [5, 5]], 0, id="too_small_no_interior"),
        pytest.param([[7]], 0, id="single_cell"),
        pytest.param([[5, 5, 5], [5, 0, 5], [5, 5, 5]], 5, id="one_pit"),
        pytest.param([[5, 5, 5], [5, 0, 5], [5, 2, 5]], 2, id="leak_through_low_wall"),
        pytest.param([[3, 3, 3, 3], [3, 1, 9, 3], [3, 3, 3, 3]], 2, id="tall_inner_cell_holds_none"),
    ],
)
def test_trap_rain_water(height_map, want):
    assert Solution().trapRainWater(height_map) == want


def test_matches_naive():
    rng = random.Random(407)
    for _ in range(300):
        hm = random_map(rng, rng.randint(1, 8), rng.randint(1, 8), rng.randint(0, 9))
        assert Solution().trapRainWater(hm) == trap_naive(hm), hm


def test_bowl_200x200():
    # LeetCode's limits: m, n <= 200, heights <= 2*10^4.
    size, wall = 200, 20000
    hm = [[wall if i in (0, size - 1) or j in (0, size - 1) else 0 for j in range(size)] for i in range(size)]
    assert Solution().trapRainWater(hm) == (size - 2) ** 2 * wall


def test_random_40x40_matches_naive():
    hm = random_map(random.Random(1), 40, 40, 20000)
    assert Solution().trapRainWater(hm) == trap_naive(hm)
