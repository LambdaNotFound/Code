//! LeetCode DP problems: cheapest flights within k stops

pub struct Solution;

impl Solution {
    /**
     * 787. Cheapest Flights Within K Stops
     *
     * Bellman-Ford is essentially DP. At most k stops means at most k+1 flights,
     * so k+1 rounds of relaxing every flight, each round reading only the round
     * before, so one round never chains two flights. Go keeps every round's row
     * and an infinity sentinel; here a copy of the previous row is enough, and
     * None marks a city not reached yet, so no sentinel can overflow.
     *
     * Time: O(k × E), E the number of flights
     * Space: O(n)
     * translated from go/dsa/dp/find_cheapest_price.go
     */
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        let mut cost: Vec<Option<i32>> = vec![None; n as usize];
        cost[src as usize] = Some(0);
        for _ in 0..=k {
            let prev = cost.clone(); // relax from the previous round only
            for flight in &flights {
                let (from, to, price) = (flight[0] as usize, flight[1] as usize, flight[2]);
                if let Some(base) = prev[from] {
                    let via = base + price;
                    if cost[to].is_none_or(|current| via < current) {
                        cost[to] = Some(via);
                    }
                }
            }
        }
        cost[dst as usize].unwrap_or(-1)
    }
}

/**
 * Tests: Go's cases from go/dsa/dp/find_cheapest_price_test.go, plus a check
 * against trying every route.
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_cheapest_price() {
        // same cases as Test_findCheapestPrice in go/dsa/dp/find_cheapest_price_test.go
        type Case = (i32, &'static [[i32; 3]], i32, i32, i32, i32);
        let cases: [Case; 6] = [
            (
                4,
                &[
                    [0, 1, 100],
                    [1, 2, 100],
                    [2, 0, 100],
                    [1, 3, 600],
                    [2, 3, 200],
                ],
                0,
                3,
                1,
                700,
            ),
            (3, &[[0, 1, 100], [1, 2, 100], [0, 2, 500]], 0, 2, 1, 200),
            (3, &[[0, 1, 100], [1, 2, 100], [0, 2, 500]], 0, 2, 0, 500), // direct flights only
            (3, &[[0, 1, 100]], 0, 2, 1, -1),                            // unreachable
            (2, &[[0, 1, 50]], 0, 0, 0, 0),                              // src == dst
            // the cheap route needs 3 stops, one more than allowed
            (
                5,
                &[[0, 1, 1], [1, 2, 1], [2, 3, 1], [3, 4, 1], [0, 4, 100]],
                0,
                4,
                2,
                100,
            ),
        ];
        for (n, flights, src, dst, k, want) in cases {
            let flights: Vec<Vec<i32>> = flights.iter().map(|f| f.to_vec()).collect();
            assert_eq!(
                Solution::find_cheapest_price(n, flights.clone(), src, dst, k),
                want,
                "{flights:?}"
            );
        }
    }

    /// The cheapest route of at most k + 1 flights that never revisits a city.
    fn cheapest_route(
        n: usize,
        price: &[Vec<Option<i32>>],
        at: usize,
        dst: usize,
        flights_left: usize,
        seen: &mut Vec<bool>,
    ) -> Option<i32> {
        if at == dst {
            return Some(0);
        }
        if flights_left == 0 {
            return None;
        }
        let mut best: Option<i32> = None;
        for next in 0..n {
            if let Some(p) = price[at][next]
                && !seen[next]
            {
                seen[next] = true;
                if let Some(rest) = cheapest_route(n, price, next, dst, flights_left - 1, seen) {
                    best = Some(best.map_or(p + rest, |b| b.min(p + rest)));
                }
                seen[next] = false;
            }
        }
        best
    }

    #[test]
    fn find_cheapest_price_matches_every_route() {
        let mut state: u64 = 787;
        let mut next = |n: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % n
        };
        for _ in 0..200 {
            let n = 2 + next(4) as usize;
            let mut price = vec![vec![None; n]; n];
            let mut flights = Vec::new();
            for (u, row) in price.iter_mut().enumerate() {
                for (v, slot) in row.iter_mut().enumerate() {
                    if u != v && next(2) == 0 {
                        let p = 1 + next(20) as i32;
                        *slot = Some(p);
                        flights.push(vec![u as i32, v as i32, p]);
                    }
                }
            }
            let src = next(n as u64) as usize;
            let dst = (src + 1 + next(n as u64 - 1) as usize) % n;
            let k = next(n as u64) as usize;
            let mut seen = vec![false; n];
            seen[src] = true;
            let want = cheapest_route(n, &price, src, dst, k + 1, &mut seen).unwrap_or(-1);
            let got = Solution::find_cheapest_price(
                n as i32,
                flights.clone(),
                src as i32,
                dst as i32,
                k as i32,
            );
            assert_eq!(got, want, "{flights:?} {src}->{dst} k={k}");
        }
    }
}
