"""
Unit tests for sparse_vector_dot_product.py — LeetCode 1570
"""

import random

import pytest

from dsa.two_pointers.sparse_vector_dot_product import SparseVector, SparseVectorMap

CLASSES = [SparseVector, SparseVectorMap]


@pytest.mark.parametrize("cls", CLASSES)
@pytest.mark.parametrize("nums1, nums2, want", [
    # same cases as Test_dotProduct in go/dsa/two_pointers/sparse_vector_dot_product_test.go
    ([1, 0, 0, 2, 3], [0, 3, 0, 4, 0], 8),
    ([0, 0, 0], [1, 2, 3], 0),
    ([1, 2, 3], [0, 0, 0], 0),
    ([1, 0], [0, 1], 0),
    ([5], [3], 15),
    ([1, 2, 3], [4, 5, 6], 32),
    ([-1, 0, 2], [3, 0, -4], -11),
])
def test_dotProduct(cls, nums1, nums2, want):
    assert cls(nums1).dotProduct(cls(nums2)) == want


def test_dotProduct_matches_brute():
    rng = random.Random(7)

    def check(nums1: list[int], nums2: list[int]) -> None:
        want = sum(a * b for a, b in zip(nums1, nums2))
        for cls in CLASSES:
            assert cls(nums1).dotProduct(cls(nums2)) == want, (cls.__name__, nums1, nums2)

    for _ in range(3000):
        n = rng.randint(1, 10)
        check([rng.randint(0, 2) for _ in range(n)], [rng.randint(0, 2) for _ in range(n)])

    # LeetCode's limits: 10^5 entries in [0, 100], one dense and one sparse
    dense = [rng.randint(0, 100) for _ in range(100000)]
    sparse = [0] * 100000
    for _ in range(1000):
        sparse[rng.randrange(100000)] = rng.randint(0, 100)
    check(dense, sparse)
    check(dense, dense)
