"""
Unit tests for optimal_account_balancing_alt.py — LeetCode 465: Optimal Account Balancing
"""

import pytest

from dsa.backtracking.optimal_account_balancing_alt import Solution


@pytest.mark.parametrize("transactions, want", [
    # same cases as Test_minTransfersAlt in go/dsa/backtracking/optimal_account_balancing_alt_test.go
    ([[0, 1, 10], [2, 0, 5]],                        2),
    ([[0, 1, 10], [1, 0, 1], [1, 2, 5], [2, 0, 5]],  1),
    ([[0, 1, 5], [1, 0, 5]],                         0),
    ([[0, 1, 10], [1, 2, 10], [2, 0, 10]],           0),  # all balances are zero
    ([[0, 1, 100]],                                  1),
    # two independent zero-sum pairs
    ([[0, 1, 3], [2, 3, 7]],                         2),
])
def test_minTransfersAlt(transactions, want):
    assert Solution().minTransfersAlt(transactions) == want
