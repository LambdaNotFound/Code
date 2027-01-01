import unittest

from boxes import Box
from loading import is_safe


class IsSafeTest(unittest.TestCase):
    def test_room_to_spare(self):
        self.assertTrue(is_safe([[Box("a", 400), Box("b", 500)]], 1000))

    def test_too_heavy(self):
        self.assertFalse(is_safe([[Box("a", 600), Box("b", 500)], []], 1000))

    def test_exactly_full(self):
        self.assertTrue(is_safe([[Box("a", 600), Box("b", 400)]], 1000))
