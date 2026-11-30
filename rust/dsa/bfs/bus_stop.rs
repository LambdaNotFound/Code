use std::collections::{HashMap, HashSet, VecDeque};

pub struct Solution;

impl Solution {
    /**
     * 815. Bus Routes
     *
     * BFS over stops. Each bus is used once: after its first ride, every stop
     * on its route is visited. Without that check, stops that share many
     * buses rescan the same routes.
     *
     * Time: O(S) Space: O(S), where S is the total length of all routes
     * translated from go/dsa/bfs/bus_stop.go
     */
    pub fn num_buses_to_destination(routes: Vec<Vec<i32>>, source: i32, target: i32) -> i32 {
        if source == target {
            return 0;
        }

        let mut stop_to_buses: HashMap<i32, Vec<usize>> = HashMap::new();
        for (bus, route) in routes.iter().enumerate() {
            for &stop in route {
                stop_to_buses.entry(stop).or_default().push(bus);
            }
        }

        // the queue carries each stop's bus count, so visited is only a set
        let mut visited = HashSet::from([source]);
        let mut used_buses = vec![false; routes.len()];
        let mut queue = VecDeque::from([(source, 0)]);
        while let Some((current, taken)) = queue.pop_front() {
            for &bus in stop_to_buses.get(&current).into_iter().flatten() {
                if used_buses[bus] {
                    continue;
                }
                used_buses[bus] = true;
                for &stop in &routes[bus] {
                    // insert() returns false if the stop was already there
                    if visited.insert(stop) {
                        if stop == target {
                            return taken + 1;
                        }
                        queue.push_back((stop, taken + 1));
                    }
                }
            }
        }
        -1
    }

    // BFS over buses instead of stops: each level is one more bus. remove()
    // takes a stop's buses out of the map, so each stop is expanded only once.
    pub fn num_buses_to_destination_claude(routes: Vec<Vec<i32>>, source: i32, target: i32) -> i32 {
        if source == target {
            return 0;
        }

        let mut stop_to_buses: HashMap<i32, Vec<usize>> = HashMap::new();
        for (bus, route) in routes.iter().enumerate() {
            for &stop in route {
                stop_to_buses.entry(stop).or_default().push(bus);
            }
        }

        let mut boarded = vec![false; routes.len()];
        let mut level = stop_to_buses.remove(&source).unwrap_or_default();
        for &bus in &level {
            boarded[bus] = true;
        }

        let mut buses = 1; // already boarded the first bus
        while !level.is_empty() {
            let mut next_level = Vec::new();
            for stop in level.iter().flat_map(|&bus| &routes[bus]) {
                if *stop == target {
                    return buses;
                }
                for bus in stop_to_buses.remove(stop).unwrap_or_default() {
                    if !boarded[bus] {
                        boarded[bus] = true;
                        next_level.push(bus);
                    }
                }
            }
            level = next_level;
            buses += 1;
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn num_buses_to_destination() {
        let cases = [
            // same cases as Test_numBusesToDestination in go/dsa/bfs/bus_stop_test.go
            (vec![vec![1, 2, 7], vec![3, 6, 7]], 1, 6, 2),
            (vec![vec![7, 12], vec![4, 5, 15], vec![6]], 15, 12, -1),
            (vec![vec![1, 2, 3]], 1, 1, 0),
            (vec![vec![1, 2, 3, 4]], 1, 4, 1),
            (vec![vec![1, 2], vec![2, 3]], 1, 3, 2),
            (vec![vec![1, 2], vec![2, 3], vec![3, 4]], 1, 4, 3),
            // stop numbers that are also route indexes
            (
                vec![vec![0, 1], vec![1, 2], vec![2, 3], vec![3, 4]],
                0,
                4,
                4,
            ),
            (vec![vec![1, 2]], 5, 5, 0), // on no route
            (vec![vec![1, 2, 3]], 1, 5, -1),
            (vec![vec![1, 2, 3]], 5, 1, -1), // source on no route
        ];
        for (routes, source, target, want) in cases {
            assert_eq!(
                Solution::num_buses_to_destination(routes.clone(), source, target),
                want,
                "{routes:?}, {source} to {target}"
            );
            assert_eq!(
                Solution::num_buses_to_destination_claude(routes.clone(), source, target),
                want,
                "claude: {routes:?}, {source} to {target}"
            );
        }
    }
}
