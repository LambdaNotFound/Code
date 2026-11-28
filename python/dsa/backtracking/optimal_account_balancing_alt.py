from collections import defaultdict


class Solution:
    """
    465. Optimal Account Balancing

    Greedy (sorted/heap) does not guarantee minimal transactions.

    DFS works because it explores all possible pairings.
    translated from go/dsa/backtracking/optimal_account_balancing_alt.go
    """

    def minTransfersAlt(self, transactions: list[list[int]]) -> int:
        balance: defaultdict[int, int] = defaultdict(int)
        for sender, receiver, amount in transactions:
            balance[sender] -= amount
            balance[receiver] += amount

        debts = [v for v in balance.values() if v != 0]  # collect non-zero balances

        def dfs(start: int) -> int:
            # skip settled accounts
            while start < len(debts) and debts[start] == 0:
                start += 1
            if start == len(debts):
                return 0

            res = float("inf")
            for i in range(start + 1, len(debts)):
                if debts[start] * debts[i] < 0:  # only settle opposite signs
                    debts[i] += debts[start]  # settle start with i
                    res = min(res, 1 + dfs(start + 1))
                    debts[i] -= debts[start]  # backtrack

                    if debts[i] + debts[start] == 0:  # pruning: avoid duplicate states
                        break
            return res

        return dfs(0)
