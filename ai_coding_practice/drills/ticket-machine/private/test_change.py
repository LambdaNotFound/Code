import unittest

from till import Till


class ChangeTest(unittest.TestCase):
    def test_other_combinations(self):
        till = Till({100: 0, 50: 1, 20: 3, 10: 0})
        self.assertEqual(till.pay_out(60), [20, 20, 20])
        self.assertEqual(till.counts, {100: 0, 50: 1, 20: 0, 10: 0})
        self.assertIsNone(till.pay_out(60))
