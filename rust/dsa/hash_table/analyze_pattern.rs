//! LeetCode hash table problems: analyze user website visit pattern

use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    /**
     * 1152. Analyze User Website Visit Pattern
     *
     * Each visit is username[i], timestamp[i] and website[i]. A pattern is three
     * websites in order, and its score is the number of users who visited them
     * in that order, not necessarily one right after another. Return the
     * pattern with the highest score, the lexicographically smallest on a tie.
     *
     * Group the visits by user and sort each user's by time, then count every
     * ordered triple of a user's websites once per user: a set per user makes
     * a user who repeats a pattern still add only 1. Every pattern with the top
     * score is collected, and the smallest wins. Patterns are arrays of &str
     * borrowed from website, so counting copies no strings.
     *
     * Time: O(n log n + U × L³), U users with at most L visits each
     * Space: O(P), P the distinct patterns
     * translated from go/dsa/hash_table/analyze_pattern.go
     */
    pub fn most_visited_pattern(
        username: Vec<String>,
        timestamp: Vec<i32>,
        website: Vec<String>,
    ) -> Vec<String> {
        let score = Self::score_patterns(&username, &timestamp, &website);
        let top = score.values().copied().max().unwrap_or(0);
        let mut best: Vec<[&str; 3]> = score
            .into_iter()
            .filter(|&(_, count)| count == top)
            .map(|(p, _)| p)
            .collect();
        best.sort_unstable();
        best[0].iter().map(|site| site.to_string()).collect()
    }

    /// Each pattern's score: how many users visited its sites in order.
    fn score_patterns<'a>(
        username: &'a [String],
        timestamp: &[i32],
        website: &'a [String],
    ) -> HashMap<[&'a str; 3], i32> {
        let mut visits: HashMap<&str, Vec<(i32, &str)>> = HashMap::new();
        for ((user, &time), site) in username.iter().zip(timestamp).zip(website) {
            visits.entry(user).or_default().push((time, site));
        }
        let mut score = HashMap::new();
        for user_visits in visits.values_mut() {
            user_visits.sort_unstable();
            let sites: Vec<&str> = user_visits.iter().map(|&(_, site)| site).collect();
            let mut seen = HashSet::new();
            for i in 0..sites.len() {
                for j in i + 1..sites.len() {
                    for k in j + 1..sites.len() {
                        seen.insert([sites[i], sites[j], sites[k]]);
                    }
                }
            }
            for pattern in seen {
                *score.entry(pattern).or_insert(0) += 1;
            }
        }
        score
    }

    // most_visited_pattern_claude: the same once-per-user count, with the best
    // pattern found in one pass: the highest score, and on a tie the smallest
    // pattern, without collecting every tie first.
    // Time: O(n log n + U × L³)
    // Space: O(P)
    pub fn most_visited_pattern_claude(
        username: Vec<String>,
        timestamp: Vec<i32>,
        website: Vec<String>,
    ) -> Vec<String> {
        let score = Self::score_patterns(&username, &timestamp, &website);
        let best = score
            .into_iter()
            .min_by(|(a, a_count), (b, b_count)| b_count.cmp(a_count).then_with(|| a.cmp(b)))
            .map(|(pattern, _)| pattern)
            .unwrap_or_default();
        best.iter().map(|site| site.to_string()).collect()
    }
}

/**
 * Tests: Go's cases from go/dsa/hash_table/analyze_pattern_test.go, run on
 * both versions, plus a check against scoring every possible pattern.
 */
#[cfg(test)]
mod tests {
    use super::*;

    type Visited = fn(Vec<String>, Vec<i32>, Vec<String>) -> Vec<String>;
    const VERSIONS: [(&str, Visited); 2] = [
        ("collect_ties", Solution::most_visited_pattern),
        ("one_pass", Solution::most_visited_pattern_claude),
    ];

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn most_visited_pattern() {
        // same cases as Test_mostVisitedPattern in go/dsa/hash_table/analyze_pattern_test.go
        type Case = (
            Vec<&'static str>,
            Vec<i32>,
            Vec<&'static str>,
            [&'static str; 3],
        );
        let cases: Vec<Case> = vec![
            (
                vec![
                    "joe", "joe", "joe", "james", "james", "james", "james", "mary", "mary", "mary",
                ],
                (1..=10).collect(),
                vec![
                    "home", "about", "career", "home", "cart", "maps", "home", "home", "about",
                    "career",
                ],
                ["home", "about", "career"],
            ),
            (
                vec!["alice"; 3].into_iter().chain(vec!["bob"; 3]).collect(),
                (1..=6).collect(),
                vec!["a", "b", "c", "a", "b", "c"],
                ["a", "b", "c"],
            ),
            (
                vec!["u"; 3],
                vec![3, 1, 2],
                vec!["z", "x", "y"],
                ["x", "y", "z"],
            ),
            (
                vec!["alice"; 3].into_iter().chain(vec!["bob"; 3]).collect(),
                (1..=6).collect(),
                vec!["a", "b", "c", "d", "e", "f"],
                ["a", "b", "c"],
            ),
            (
                vec!["alice"; 3].into_iter().chain(vec!["bob"; 2]).collect(),
                (1..=5).collect(),
                vec!["x", "y", "z", "x", "y"],
                ["x", "y", "z"],
            ),
            (
                vec!["alice"; 3].into_iter().chain(vec!["bob"; 3]).collect(),
                (1..=6).collect(),
                vec!["a", "b", "c", "a", "d", "e"],
                ["a", "b", "c"],
            ),
            (
                vec!["alice"; 3].into_iter().chain(vec!["bob"; 3]).collect(),
                (1..=6).collect(),
                vec!["a", "b", "c", "a", "b", "d"],
                ["a", "b", "c"],
            ),
            // u1 repeats x, y, z: one user, so (x, y, z) scores 1 while (a, b, c) scores 2
            (
                vec!["u1"; 6]
                    .into_iter()
                    .chain(vec!["u2"; 3])
                    .chain(vec!["u3"; 3])
                    .collect(),
                vec![1, 2, 3, 4, 5, 6, 1, 2, 3, 1, 2, 3],
                vec!["x", "y", "z", "x", "y", "z", "a", "b", "c", "a", "b", "c"],
                ["a", "b", "c"],
            ),
        ];
        for (name, visited) in VERSIONS {
            for (users, times, sites, want) in &cases {
                assert_eq!(
                    visited(strings(users), times.clone(), strings(sites)),
                    strings(want),
                    "{name}: {sites:?}"
                );
            }
        }
    }

    /// Score every possible pattern by asking each user whether it is a
    /// subsequence of their visits in time order.
    fn reference(username: &[String], timestamp: &[i32], website: &[String]) -> Vec<String> {
        let mut order: Vec<usize> = (0..username.len()).collect();
        order.sort_by_key(|&i| timestamp[i]);
        let mut visits: HashMap<&str, Vec<&str>> = HashMap::new();
        for &i in &order {
            visits.entry(&username[i]).or_default().push(&website[i]);
        }
        let mut names: Vec<&str> = website.iter().map(String::as_str).collect();
        names.sort_unstable();
        names.dedup();
        let has = |pattern: [&str; 3], seq: &[&str]| {
            let mut k = 0;
            for &site in seq {
                if k < 3 && site == pattern[k] {
                    k += 1;
                }
            }
            k == 3
        };
        let mut best: Option<([&str; 3], usize)> = None;
        for &a in &names {
            for &b in &names {
                for &c in &names {
                    let score = visits.values().filter(|seq| has([a, b, c], seq)).count();
                    if best.is_none_or(|(_, top)| score > top) {
                        best = Some(([a, b, c], score)); // first in lexicographic order wins ties
                    }
                }
            }
        }
        best.map(|(p, _)| p.iter().map(|s| s.to_string()).collect())
            .unwrap_or_default()
    }

    #[test]
    fn most_visited_pattern_matches_reference() {
        let mut state: u64 = 1152;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..300 {
            let n = 3 + next(10) as usize;
            let mut username: Vec<String> = (0..n)
                .map(|_| ["ann", "bob", "cid"][next(3) as usize].to_string())
                .collect();
            username[..3].fill("ann".to_string()); // someone has 3 visits
            let mut timestamp: Vec<i32> = (0..n as i32).collect();
            for i in (1..n).rev() {
                timestamp.swap(i, next(i as u64 + 1) as usize); // distinct times, shuffled
            }
            let website: Vec<String> = (0..n)
                .map(|_| ["a", "b", "c", "d"][next(4) as usize].to_string())
                .collect();
            let want = reference(&username, &timestamp, &website);
            for (name, visited) in VERSIONS {
                assert_eq!(
                    visited(username.clone(), timestamp.clone(), website.clone()),
                    want,
                    "{name}: {username:?} {timestamp:?} {website:?}"
                );
            }
        }
    }
}
