"""Runs a lift for a while."""


def run_lift(lift, calls, seconds):
    """Calls maps a second to a floor. Return (second, floor) for every stop."""
    stops = []
    for second in range(seconds):
        if second in calls:
            lift.call(calls[second])
        floor = lift.step()
        if floor is not None:
            stops.append((second, floor))
    return stops
