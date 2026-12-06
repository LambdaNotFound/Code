//! LeetCode design problems: hit counter

use std::collections::{HashMap, VecDeque};

/**
 * 362. Design Hit Counter
 *
 * Design a hit counter that records timestamps of incoming hits and efficiently queries
 * the number of hits within the past 5 minutes (300 seconds) using a sliding window.
 * Timestamps arrive in non-decreasing order.
 *
 * 0. Hashmap + queue
 * 1. circular buffer
 *
 * follow up: accessed by multi-thread
 *
 * get_hits evicts old timestamps, so it takes &mut self where LeetCode's
 * template has &self.
 *
 * Time: hit O(1); get_hits O(1) amortized, since each timestamp leaves the queue once
 * Space: O(W) for W distinct timestamps not yet evicted (at most 300 right after get_hits)
 * translated from go/dsa/design/hit_count.go
 */
#[derive(Default)]
pub struct HitCounter {
    queue: VecDeque<i32>,      // distinct timestamps, oldest first
    counts: HashMap<i32, i32>, // hits at each timestamp
    total: i32,
}

impl HitCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hit(&mut self, timestamp: i32) {
        let count = self.counts.entry(timestamp).or_insert(0);
        if *count == 0 {
            self.queue.push_back(timestamp);
        }
        *count += 1;
        self.total += 1;
    }

    pub fn get_hits(&mut self, timestamp: i32) -> i32 {
        while let Some(&oldest) = self.queue.front() {
            if oldest > timestamp - 300 {
                break;
            }
            self.queue.pop_front();
            self.total -= self.counts.remove(&oldest).unwrap_or(0);
        }
        self.total
    }
}

// CircularBufferHitCounter: one slot per second of the window, keyed by
// timestamp % 300. A slot holding an older timestamp is stale and gets reset.
// Time: hit O(1), get_hits O(300)
// Space: O(300)
pub struct CircularBufferHitCounter {
    timestamps: [i32; 300],
    counts: [i32; 300],
}

impl CircularBufferHitCounter {
    pub fn new() -> Self {
        CircularBufferHitCounter {
            timestamps: [0; 300],
            counts: [0; 300],
        }
    }

    pub fn hit(&mut self, timestamp: i32) {
        let idx = (timestamp % 300) as usize;
        if self.timestamps[idx] == timestamp {
            self.counts[idx] += 1;
        } else {
            self.timestamps[idx] = timestamp;
            self.counts[idx] = 1;
        }
    }

    pub fn get_hits(&self, timestamp: i32) -> i32 {
        self.timestamps
            .iter()
            .zip(&self.counts)
            .filter(|&(&ts, _)| ts > timestamp - 300)
            .map(|(_, &count)| count)
            .sum()
    }
}

impl Default for CircularBufferHitCounter {
    fn default() -> Self {
        Self::new()
    }
}

/**
 * Tests: Go's cases from go/dsa/design/hit_count_test.go, plus edge cases.
 */
#[cfg(test)]
mod tests {
    use super::*;

    enum Op {
        Hit(i32),
        Get(i32, i32), // timestamp, want
    }
    use Op::{Get, Hit};

    trait Counter {
        fn hit(&mut self, timestamp: i32);
        fn get_hits(&mut self, timestamp: i32) -> i32;
    }
    impl Counter for HitCounter {
        fn hit(&mut self, timestamp: i32) {
            HitCounter::hit(self, timestamp)
        }
        fn get_hits(&mut self, timestamp: i32) -> i32 {
            HitCounter::get_hits(self, timestamp)
        }
    }
    impl Counter for CircularBufferHitCounter {
        fn hit(&mut self, timestamp: i32) {
            CircularBufferHitCounter::hit(self, timestamp)
        }
        fn get_hits(&mut self, timestamp: i32) -> i32 {
            CircularBufferHitCounter::get_hits(self, timestamp)
        }
    }

    fn counters() -> [(&'static str, Box<dyn Counter>); 2] {
        [
            ("queue", Box::new(HitCounter::new())),
            ("circular", Box::new(CircularBufferHitCounter::new())),
        ]
    }

    #[test]
    fn hit_counter() {
        let cases: [&[Op]; 12] = [
            // same cases as Test_HitCounter and Test_CircularBufferHitCounter in
            // go/dsa/design/hit_count_test.go
            &[Get(100, 0)],
            &[Hit(1), Get(1, 1)],
            &[Hit(1), Hit(1), Hit(1), Get(1, 3)],
            &[Hit(1), Get(302, 0)],
            &[Hit(1), Get(301, 0)], // window (1, 301] excludes 1
            &[Hit(2), Get(301, 1)], // and includes 2
            &[Hit(1), Hit(1), Hit(301), Get(301, 1)], // 1 and 301 share a slot
            &[Hit(1), Hit(2), Hit(3), Get(4, 3)],
            &[Hit(1), Hit(100), Hit(200), Get(302, 2)],
            &[
                Hit(1),
                Hit(2),
                Hit(3),
                Get(4, 3),
                Hit(300),
                Get(300, 4),
                Get(301, 3),
            ], // LeetCode's
            &[Hit(5), Get(10, 1), Get(400, 0), Hit(400), Get(400, 1)],
            &[Hit(2_000_000_000), Get(2_000_000_000, 1)], // LeetCode's largest timestamp
        ];
        for ops in cases {
            for (name, mut hc) in counters() {
                for (i, op) in ops.iter().enumerate() {
                    match *op {
                        Hit(t) => hc.hit(t),
                        Get(t, want) => assert_eq!(hc.get_hits(t), want, "{name} step {i}"),
                    }
                }
            }
        }
    }

    #[test]
    fn matches_scan() {
        for (name, mut hc) in counters() {
            let mut seed: u64 = 362;
            let mut next = |n: u64| {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (seed >> 33) % n
            };
            let (mut hits, mut now) = (Vec::new(), 1);
            for _ in 0..3000 {
                now += [0, 0, 1, 7, 150][next(5) as usize];
                if next(2) == 0 {
                    hc.hit(now);
                    hits.push(now);
                } else {
                    let want = hits.iter().filter(|&&t| t > now - 300).count() as i32;
                    assert_eq!(hc.get_hits(now), want, "{name} at {now}");
                }
            }
        }
    }
}
