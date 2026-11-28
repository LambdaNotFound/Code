from collections import defaultdict


class Solution:
    """
    465. Optimal Account Balancing

    Given a list of transactions between a group of people,
    return the minimum number of transactions required to settle the debt.

    Input: [[0,1,10], [2,0,5]]
    Output: 2

    Input: [[0,1,10], [1,0,1], [1,2,5], [2,0,5]]
    Output: 1
    Person #1 only needs to give person #0 $4, and all debt is settled.

    Reduce to net balances, then settle the first unsettled balance against
    every later one of opposite sign and keep the best.
    translated from go/dsa/backtracking/optimal_account_balancing.go
    """

    def minTransfers(self, transactions: list[list[int]]) -> int:
        # Step 1: compute net balance per person
        balance: defaultdict[int, int] = defaultdict(int)
        for payer, receiver, amount in transactions:
            balance[payer] -= amount  # payer loses money
            balance[receiver] += amount  # receiver gains money

        # Step 2: collect non-zero balances only
        balances = [b for b in balance.values() if b != 0]

        # Step 3: backtrack to find minimum transactions
        def dfs(start: int) -> int:
            # skip already-settled balances
            while start < len(balances) and balances[start] == 0:
                start += 1
            if start == len(balances):  # base case: all balances settled
                return 0

            result = float("inf")
            for j in range(start + 1, len(balances)):
                # pruning: skip same sign — can't settle debt with debt
                if balances[start] * balances[j] > 0:
                    continue

                balances[j] += balances[start]  # settle balances[start] against balances[j]
                result = min(result, 1 + dfs(start + 1))
                balances[j] -= balances[start]  # undo

                # perfect cancellation — can't do better
                if balances[j] + balances[start] == 0:
                    break
            return result

        return dfs(0)

    # Bitmask DP alternative: a group of people whose balances sum to zero
    # settles internally in (size - 1) transfers. dp[mask] is the fewest
    # transfers that settle everyone in mask, built from a zero-sum submask
    # plus dp of the rest. Walking every submask of every mask is O(3^n).
    def minTransfersDP(self, transactions: list[list[int]]) -> int:
        balance: defaultdict[int, int] = defaultdict(int)
        for payer, receiver, amount in transactions:
            balance[payer] -= amount
            balance[receiver] += amount
        balances = [b for b in balance.values() if b != 0]

        n = len(balances)
        total = 1 << n  # 2^n subsets

        # precompute each subset's sum from the subset without its lowest bit
        subset_sum = [0] * total
        for mask in range(1, total):
            low = mask & -mask
            subset_sum[mask] = subset_sum[mask ^ low] + balances[low.bit_length() - 1]

        inf = float("inf")
        dp = [inf] * total
        dp[0] = 0
        for mask in range(1, total):
            sub = mask
            while sub:  # every non-empty submask of mask
                if subset_sum[sub] == 0 and dp[mask ^ sub] != inf:
                    dp[mask] = min(dp[mask], dp[mask ^ sub] + bin(sub).count("1") - 1)
                sub = (sub - 1) & mask

        return dp[total - 1]
