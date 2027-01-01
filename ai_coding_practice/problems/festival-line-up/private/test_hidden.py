import itertools
import random
import unittest

from acts import Act, load_acts
from lineup import best_lineup, is_playable, total_fans


def act(name, members, fans):
    return Act(name, frozenset(members), fans)


def best_by_hand(acts):
    """Tries every line-up, with its own check for clashes."""
    best = 0
    for size in range(len(acts) + 1):
        for lineup in itertools.combinations(acts, size):
            members = [m for a in lineup for m in a.members]
            if len(members) == len(set(members)):
                best = max(best, sum(a.fans for a in lineup))
    return best


class HiddenTest(unittest.TestCase):
    def test_members_have_no_stray_spaces(self):
        for a in load_acts("data/small_sheet.txt"):
            for member in a.members:
                self.assertEqual(member, member.strip())

    def test_playable_checks_every_pair(self):
        far_apart = [act("A", "x", 1), act("B", "y", 1), act("C", "z", 1), act("D", "x", 1)]
        self.assertFalse(is_playable(far_apart))
        self.assertTrue(is_playable(far_apart[:3]))

    def test_biggest_first_is_not_always_best(self):
        acts = [act("Big", "xy", 10), act("Left", "x", 7), act("Right", "y", 7)]
        self.assertEqual(total_fans(best_lineup(acts)), 14)

    def test_everyone_clashes(self):
        acts = [act("A", "x", 5), act("B", "xy", 9), act("C", "xz", 7)]
        self.assertEqual([a.name for a in best_lineup(acts)], ["B"])

    def test_input_is_left_alone(self):
        acts = [act("B", "x", 5), act("A", "y", 9)]
        before = list(acts)
        best_lineup(acts)
        self.assertEqual(acts, before)

    def test_random_small_sheets(self):
        rng = random.Random(3)
        for _ in range(300):
            people = "abcdef"[: rng.randint(1, 6)]
            acts = [
                act(str(i), rng.sample(people, rng.randint(1, min(3, len(people)))), rng.randint(1, 50))
                for i in range(rng.randint(0, 8))
            ]
            lineup = list(best_lineup(acts))
            members = [m for a in lineup for m in a.members]
            self.assertEqual(len(members), len(set(members)), acts)
            self.assertEqual(sum(a.fans for a in lineup), best_by_hand(acts), acts)
            self.assertEqual([a for a in acts if a in lineup], lineup)
