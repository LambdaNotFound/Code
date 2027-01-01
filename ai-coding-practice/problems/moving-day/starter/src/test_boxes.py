import unittest

from boxes import load_boxes


class LoadBoxesTest(unittest.TestCase):
    def setUp(self):
        self.boxes = load_boxes("data/small_move.txt")

    def test_reads_every_box(self):
        self.assertEqual([box.name for box in self.boxes][:2], ["books", "desk"])
        self.assertEqual(len(self.boxes), 6)

    def test_keeps_the_decimal(self):
        self.assertEqual(self.boxes[1].weight, 555)
