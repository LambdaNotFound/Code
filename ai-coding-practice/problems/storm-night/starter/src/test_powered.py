import unittest

from outage import powered


class PoweredTest(unittest.TestCase):
    def test_a_line(self):
        self.assertEqual(powered([("h0", "h1"), ("h1", "h2")]), {"h0", "h1", "h2"})

    def test_an_island_has_no_power(self):
        self.assertEqual(powered([("h0", "h1"), ("h2", "h3")]), {"h0", "h1"})

    def test_two_branches(self):
        cables = [("h0", "h1"), ("h0", "h2"), ("h1", "h3"), ("h2", "h4")]
        self.assertEqual(len(powered(cables)), 5)

    def test_no_cables(self):
        self.assertEqual(powered([]), {"h0"})
