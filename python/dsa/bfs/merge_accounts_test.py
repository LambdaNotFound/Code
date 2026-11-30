"""
Unit tests for merge_accounts.py — LeetCode 721: Accounts Merge
"""

import pytest

from dsa.bfs.merge_accounts import Solution, UnionFind


@pytest.mark.parametrize("method", ["accountsMerge", "accountsMergeUF"])
@pytest.mark.parametrize("accounts, want", [
    # same cases as Test_accountsMerge in go/dsa/bfs/merge_accounts_test.go
    (
        [
            ["John", "johnsmith@mail.com", "john00@mail.com"],
            ["John", "johnnybravo@mail.com"],
            ["John", "johnsmith@mail.com", "john_newyork@mail.com"],
            ["Mary", "mary@mail.com"],
        ],
        [
            ["John", "john00@mail.com", "john_newyork@mail.com", "johnsmith@mail.com"],
            ["John", "johnnybravo@mail.com"],
            ["Mary", "mary@mail.com"],
        ],
    ),
    (
        [
            ["Gabe", "Gabe0@m.co", "Gabe3@m.co", "Gabe1@m.co"],
            ["Kevin", "Kevin3@m.co", "Kevin5@m.co", "Kevin0@m.co"],
            ["Ethan", "Ethan5@m.co", "Ethan4@m.co", "Ethan0@m.co"],
        ],
        [
            ["Ethan", "Ethan0@m.co", "Ethan4@m.co", "Ethan5@m.co"],
            ["Gabe", "Gabe0@m.co", "Gabe1@m.co", "Gabe3@m.co"],
            ["Kevin", "Kevin0@m.co", "Kevin3@m.co", "Kevin5@m.co"],
        ],
    ),
    (
        [["Alex", "a@mail.com", "b@mail.com"], ["Alex", "b@mail.com", "c@mail.com"]],
        [["Alex", "a@mail.com", "b@mail.com", "c@mail.com"]],
    ),
    (
        [["A", "a1@mail.com"], ["B", "b1@mail.com"], ["C", "c1@mail.com"]],
        [["A", "a1@mail.com"], ["B", "b1@mail.com"], ["C", "c1@mail.com"]],
    ),
    # a chain: the first and last accounts share no email
    (
        [
            ["Tom", "t1@mail.com", "t2@mail.com"],
            ["Tom", "t2@mail.com", "t3@mail.com"],
            ["Tom", "t3@mail.com", "t4@mail.com"],
        ],
        [["Tom", "t1@mail.com", "t2@mail.com", "t3@mail.com", "t4@mail.com"]],
    ),
    # three accounts share one email
    (
        [
            ["Ann", "shared@mail.com", "c@mail.com"],
            ["Ann", "shared@mail.com", "a@mail.com"],
            ["Ann", "b@mail.com", "shared@mail.com"],
        ],
        [["Ann", "a@mail.com", "b@mail.com", "c@mail.com", "shared@mail.com"]],
    ),
    # same name, no shared email
    (
        [["Sam", "s1@mail.com"], ["Sam", "s2@mail.com"]],
        [["Sam", "s1@mail.com"], ["Sam", "s2@mail.com"]],
    ),
])
def test_accountsMerge(method, accounts, want):
    # accounts come in any order, but each one's emails must be sorted
    assert sorted(getattr(Solution(), method)(accounts)) == sorted(want)


class TestUnionFind:
    # same cases as Test_UnionFind in go/dsa/bfs/merge_accounts_test.go

    def test_find_returns_own_index(self):
        uf = UnionFind(3)
        assert [uf.find(x) for x in range(3)] == [0, 1, 2]

    def test_union_merges_two_sets(self):
        uf = UnionFind(3)
        uf.union(0, 1)
        assert uf.find(0) == uf.find(1) != uf.find(2)

    def test_union_is_idempotent(self):
        uf = UnionFind(2)
        uf.union(0, 1)
        root = uf.find(0)
        uf.union(0, 1)
        assert uf.find(0) == root

    def test_chain_shares_one_root(self):
        uf = UnionFind(4)
        for x in range(3):
            uf.union(x, x + 1)
        assert len({uf.find(x) for x in range(4)}) == 1

    def test_find_on_a_chain_longer_than_the_recursion_limit(self):
        n = 5_000
        uf = UnionFind(n)
        uf.parent = [min(x + 1, n - 1) for x in range(n)]
        assert uf.find(0) == n - 1
