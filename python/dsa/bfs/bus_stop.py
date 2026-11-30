from collections import defaultdict, deque


class Solution:
    """
    815. Bus Routes

    BFS over stops. Each bus is used once: after its first ride, every stop on
    its route is visited. Without that check, stops that share many buses
    rescan the same routes.

    Time: O(S) Space: O(S), where S is the total length of all routes
    translated from go/dsa/bfs/bus_stop.go
    """

    def numBusesToDestination(self, routes: list[list[int]], source: int, target: int) -> int:
        if source == target:
            return 0

        stop_to_buses = defaultdict(list)
        for bus, route in enumerate(routes):
            for stop in route:
                stop_to_buses[stop].append(bus)

        queue = deque([source])
        buses_taken = {source: 0}  # stop → number of buses; also the visited set
        used_buses: set[int] = set()
        while queue:
            current = queue.popleft()
            for bus in stop_to_buses.get(current, ()):
                if bus in used_buses:
                    continue
                used_buses.add(bus)
                for stop in routes[bus]:
                    if stop in buses_taken:
                        continue
                    buses_taken[stop] = buses_taken[current] + 1
                    if stop == target:
                        return buses_taken[stop]
                    queue.append(stop)
        return -1

    # BFS over buses instead of stops: each level is one more bus. pop() takes
    # a stop's buses out of the map, so each stop is expanded only once.
    def numBusesToDestinationClaude(
        self, routes: list[list[int]], source: int, target: int
    ) -> int:
        if source == target:
            return 0

        stop_to_buses = defaultdict(list)
        for bus, route in enumerate(routes):
            for stop in route:
                stop_to_buses[stop].append(bus)

        queue = deque(stop_to_buses.pop(source, ()))
        boarded = set(queue)
        buses = 1  # already boarded the first bus
        while queue:
            for _ in range(len(queue)):
                for stop in routes[queue.popleft()]:
                    if stop == target:
                        return buses
                    for bus in stop_to_buses.pop(stop, ()):
                        if bus not in boarded:
                            boarded.add(bus)
                            queue.append(bus)
            buses += 1
        return -1
