import unittest

from desert import Desert
from drive import is_safe

LINE = Desert(["SWW..G", "######", "######", "######", "######", "######"])
ROUTE = [(0, column) for column in range(6)]


class IsSafeTest(unittest.TestCase):
    def test_enough_water(self):
        self.assertTrue(is_safe(LINE, ROUTE, 3))

    def test_a_well_only_fills_the_tank(self):
        self.assertFalse(is_safe(LINE, ROUTE, 2))

    def test_no_jumping(self):
        self.assertFalse(is_safe(LINE, [(0, 0), (0, 5)], 9))
