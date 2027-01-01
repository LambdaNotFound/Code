import unittest

from acts import Act, load_acts
from lineup import best_lineup, is_playable, total_fans


class BestLineupTest(unittest.TestCase):
    def test_small_sheet(self):
        lineup = best_lineup(load_acts("data/small_sheet.txt"))
        self.assertTrue(is_playable(lineup))
        self.assertEqual(total_fans(lineup), 1060)

    def test_keeps_the_order_they_applied(self):
        acts = [Act("B", frozenset({"Bo"}), 10), Act("A", frozenset({"Ana"}), 90)]
        self.assertEqual([act.name for act in best_lineup(acts)], ["B", "A"])

    def test_nobody_applied(self):
        self.assertEqual(list(best_lineup([])), [])
