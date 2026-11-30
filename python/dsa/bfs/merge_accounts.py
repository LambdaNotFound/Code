from collections import defaultdict, deque


class Solution:
    """
    721. Accounts Merge

    Two accounts definitely belong to the same person if there is some common
    email to both accounts. Two accounts with the same name may still belong
    to different people.

    BFS over accounts, where a shared email is an edge.

    Time: O(N*K * log(N*K)), from sorting N accounts of K emails each
    Space: O(N*K)
    translated from go/dsa/bfs/merge_accounts.go
    """

    def accountsMerge(self, accounts: list[list[str]]) -> list[list[str]]:
        # map each email to all account indices that contain it
        email_to_accounts = defaultdict(list)
        for i, (_, *emails) in enumerate(accounts):
            for email in emails:
                email_to_accounts[email].append(i)

        result: list[list[str]] = []
        visited = [False] * len(accounts)
        for start, (name, *_) in enumerate(accounts):
            if visited[start]:
                continue

            # BFS to collect the emails of all connected accounts
            visited[start] = True
            queue = deque([start])
            merged: set[str] = set()
            while queue:
                for email in accounts[queue.popleft()][1:]:
                    if email in merged:
                        continue
                    merged.add(email)
                    for neighbor in email_to_accounts[email]:
                        if not visited[neighbor]:
                            visited[neighbor] = True
                            queue.append(neighbor)

            result.append([name, *sorted(merged)])
        return result

    # Union-Find version: union each account with the first one that had the
    # same email, then group the emails by root account. setdefault returns
    # that first account, or records this one if the email is new.
    def accountsMergeUF(self, accounts: list[list[str]]) -> list[list[str]]:
        uf = UnionFind(len(accounts))
        first_account: dict[str, int] = {}
        for i, (_, *emails) in enumerate(accounts):
            for email in emails:
                uf.union(i, first_account.setdefault(email, i))

        merged = defaultdict(set)
        for i, (_, *emails) in enumerate(accounts):
            merged[uf.find(i)].update(emails)
        return [[accounts[root][0], *sorted(emails)] for root, emails in merged.items()]


class UnionFind:
    def __init__(self, n: int) -> None:
        self.parent = list(range(n))

    # A loop with path halving: each step points x at its grandparent. Go's
    # recursive find could exceed CPython's call limit on a long chain.
    def find(self, x: int) -> int:
        while self.parent[x] != x:
            self.parent[x] = self.parent[self.parent[x]]
            x = self.parent[x]
        return x

    def union(self, x: int, y: int) -> None:
        self.parent[self.find(x)] = self.find(y)
