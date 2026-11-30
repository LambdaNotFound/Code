use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

pub struct Solution;

impl Solution {
    /**
     * 721. Accounts Merge
     *
     * Two accounts definitely belong to the same person if there is some
     * common email to both accounts. Two accounts with the same name may
     * still belong to different people.
     *
     * BFS over accounts, where a shared email is an edge. Emails are borrowed
     * as &str until the result is built, and a BTreeSet keeps them sorted and
     * unique.
     *
     * Time: O(N*K * log(N*K)), from sorting N accounts of K emails each
     * Space: O(N*K)
     * translated from go/dsa/bfs/merge_accounts.go
     */
    pub fn accounts_merge(accounts: Vec<Vec<String>>) -> Vec<Vec<String>> {
        // map each email to all account indices that contain it
        let mut email_to_accounts: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, account) in accounts.iter().enumerate() {
            for email in &account[1..] {
                email_to_accounts.entry(email).or_default().push(i);
            }
        }

        let mut result = Vec::new();
        let mut visited = vec![false; accounts.len()];
        for start in 0..accounts.len() {
            if visited[start] {
                continue;
            }

            // BFS to collect the emails of all connected accounts
            visited[start] = true;
            let mut queue = VecDeque::from([start]);
            let mut emails = BTreeSet::new();
            while let Some(i) = queue.pop_front() {
                for email in &accounts[i][1..] {
                    if !emails.insert(email.as_str()) {
                        continue; // already collected
                    }
                    for &neighbor in &email_to_accounts[email.as_str()] {
                        if !visited[neighbor] {
                            visited[neighbor] = true;
                            queue.push_back(neighbor);
                        }
                    }
                }
            }

            result.push(Self::merged_account(&accounts[start][0], emails));
        }
        result
    }

    // Union-Find version: union each account with the first one that had the
    // same email, then group the emails by root account. or_insert returns
    // that first account, or records this one if the email is new.
    pub fn accounts_merge_uf(accounts: Vec<Vec<String>>) -> Vec<Vec<String>> {
        let mut uf = UnionFind::new(accounts.len());
        let mut first_account: HashMap<&str, usize> = HashMap::new();
        for (i, account) in accounts.iter().enumerate() {
            for email in &account[1..] {
                uf.union(i, *first_account.entry(email).or_insert(i));
            }
        }

        let mut merged: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
        for (i, account) in accounts.iter().enumerate() {
            let emails = account[1..].iter().map(String::as_str);
            merged.entry(uf.find(i)).or_default().extend(emails);
        }
        merged
            .into_iter()
            .map(|(root, emails)| Self::merged_account(&accounts[root][0], emails))
            .collect()
    }

    fn merged_account(name: &str, emails: BTreeSet<&str>) -> Vec<String> {
        std::iter::once(name)
            .chain(emails)
            .map(String::from)
            .collect()
    }
}

pub struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
        }
    }

    // A loop with path halving: each step points x at its grandparent. It
    // can't overflow the stack on a long chain, as a recursive find could.
    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    pub fn union(&mut self, x: usize, y: usize) {
        let (root_x, root_y) = (self.find(x), self.find(y));
        self.parent[root_x] = root_y;
    }
}

#[cfg(test)]
mod tests {
    use super::{Solution, UnionFind};

    type Accounts = &'static [&'static [&'static str]];

    fn owned(accounts: Accounts) -> Vec<Vec<String>> {
        accounts
            .iter()
            .map(|account| account.iter().map(|s| s.to_string()).collect())
            .collect()
    }

    /// Accounts come in any order, but each one's emails must be sorted.
    fn sorted(mut accounts: Vec<Vec<String>>) -> Vec<Vec<String>> {
        accounts.sort();
        accounts
    }

    #[test]
    fn accounts_merge() {
        let cases: &[(Accounts, Accounts)] = &[
            // same cases as Test_accountsMerge in go/dsa/bfs/merge_accounts_test.go
            (
                &[
                    &["John", "johnsmith@mail.com", "john00@mail.com"],
                    &["John", "johnnybravo@mail.com"],
                    &["John", "johnsmith@mail.com", "john_newyork@mail.com"],
                    &["Mary", "mary@mail.com"],
                ],
                &[
                    &[
                        "John",
                        "john00@mail.com",
                        "john_newyork@mail.com",
                        "johnsmith@mail.com",
                    ],
                    &["John", "johnnybravo@mail.com"],
                    &["Mary", "mary@mail.com"],
                ],
            ),
            (
                &[
                    &["Gabe", "Gabe0@m.co", "Gabe3@m.co", "Gabe1@m.co"],
                    &["Kevin", "Kevin3@m.co", "Kevin5@m.co", "Kevin0@m.co"],
                    &["Ethan", "Ethan5@m.co", "Ethan4@m.co", "Ethan0@m.co"],
                ],
                &[
                    &["Ethan", "Ethan0@m.co", "Ethan4@m.co", "Ethan5@m.co"],
                    &["Gabe", "Gabe0@m.co", "Gabe1@m.co", "Gabe3@m.co"],
                    &["Kevin", "Kevin0@m.co", "Kevin3@m.co", "Kevin5@m.co"],
                ],
            ),
            (
                &[
                    &["Alex", "a@mail.com", "b@mail.com"],
                    &["Alex", "b@mail.com", "c@mail.com"],
                ],
                &[&["Alex", "a@mail.com", "b@mail.com", "c@mail.com"]],
            ),
            (
                &[
                    &["A", "a1@mail.com"],
                    &["B", "b1@mail.com"],
                    &["C", "c1@mail.com"],
                ],
                &[
                    &["A", "a1@mail.com"],
                    &["B", "b1@mail.com"],
                    &["C", "c1@mail.com"],
                ],
            ),
            // a chain: the first and last accounts share no email
            (
                &[
                    &["Tom", "t1@mail.com", "t2@mail.com"],
                    &["Tom", "t2@mail.com", "t3@mail.com"],
                    &["Tom", "t3@mail.com", "t4@mail.com"],
                ],
                &[&[
                    "Tom",
                    "t1@mail.com",
                    "t2@mail.com",
                    "t3@mail.com",
                    "t4@mail.com",
                ]],
            ),
            // three accounts share one email
            (
                &[
                    &["Ann", "shared@mail.com", "c@mail.com"],
                    &["Ann", "shared@mail.com", "a@mail.com"],
                    &["Ann", "b@mail.com", "shared@mail.com"],
                ],
                &[&[
                    "Ann",
                    "a@mail.com",
                    "b@mail.com",
                    "c@mail.com",
                    "shared@mail.com",
                ]],
            ),
            // same name, no shared email
            (
                &[&["Sam", "s1@mail.com"], &["Sam", "s2@mail.com"]],
                &[&["Sam", "s1@mail.com"], &["Sam", "s2@mail.com"]],
            ),
        ];
        for &(accounts, want) in cases {
            let want = sorted(owned(want));
            assert_eq!(sorted(Solution::accounts_merge(owned(accounts))), want);
            assert_eq!(sorted(Solution::accounts_merge_uf(owned(accounts))), want);
        }
    }

    #[test]
    fn union_find() {
        // same cases as Test_UnionFind in go/dsa/bfs/merge_accounts_test.go
        let mut uf = UnionFind::new(3);
        assert_eq!([uf.find(0), uf.find(1), uf.find(2)], [0, 1, 2]);

        uf.union(0, 1);
        let root = uf.find(0);
        assert_eq!(uf.find(1), root);
        assert_ne!(uf.find(2), root);
        uf.union(0, 1); // again: nothing changes
        assert_eq!(uf.find(0), root);

        let mut uf = UnionFind::new(4);
        for x in 0..3 {
            uf.union(x, x + 1);
        }
        let root = uf.find(3);
        assert!((0..4).all(|x| uf.find(x) == root));
    }
}
