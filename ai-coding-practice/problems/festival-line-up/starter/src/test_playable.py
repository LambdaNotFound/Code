import unittest

from acts import Act
from lineup import is_playable


def act(name, *members):
    return Act(name, frozenset(members), 100)


class IsPlayableTest(unittest.TestCase):
    def test_acts_with_different_members(self):
        self.assertTrue(is_playable([act("A", "Ana"), act("B", "Bo")]))

    def test_one_musician_in_two_acts(self):
        self.assertFalse(is_playable([act("A", "Ana", "Bo"), act("B", "Bo")]))

    def test_same_musician_opens_and_closes(self):
        lineup = [act("A", "Ana"), act("B", "Bo"), act("C", "Ana", "Cleo")]
        self.assertFalse(is_playable(lineup))
