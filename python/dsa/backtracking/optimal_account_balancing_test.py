"""
Unit tests for optimal_account_balancing.py — LeetCode 465: Optimal Account Balancing
"""

import pytest

from dsa.backtracking.optimal_account_balancing import Solution

METHODS = ["minTransfers", "minTransfersDP"]


@pytest.mark.parametrize("method", METHODS)
@pytest.mark.parametrize("transactions, want", [
    # same cases as Test_minTransfers in go/dsa/backtracking/optimal_account_balancing_test.go
    ([[0, 1, 10], [2, 0, 5]],                        2),
    ([[0, 1, 10], [1, 0, 1], [1, 2, 5], [2, 0, 5]],  1),
    ([[0, 1, 5], [1, 0, 5]],                         0),
    ([[0, 1, 100]],                                  1),
    ([[0, 1, 10], [1, 2, 10]],                       1),  # 0 pays 2 directly
    ([[0, 1, 10], [1, 2, 10], [2, 0, 10]],           0),  # net balances all zero
    # two independent zero-sum pairs: settling them separately beats any chain
    ([[0, 1, 3], [2, 3, 7]],                         2),
    # balances +5 +5 -3 -7: only all four sum to zero, so 4 - 1 = 3 transfers
    ([[2, 0, 3], [3, 0, 2], [3, 1, 5]],              3),
])
def test_minTransfers(method, transactions, want):
    assert getattr(Solution(), method)(transactions) == want
