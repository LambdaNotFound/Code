import unittest

from catalogue import load_catalogue


class LoadCatalogueTest(unittest.TestCase):
    def setUp(self):
        self.catalogue = load_catalogue("data/small_catalogue.txt")

    def test_reads_every_line(self):
        self.assertEqual(set(self.catalogue), {"cart", "box", "axle", "wheel"})
        self.assertEqual(self.catalogue["axle"], {"rod": 1, "wheel": 2})

    def test_box(self):
        self.assertEqual(self.catalogue["box"], {"plank": 7, "nail": 8})
