import unittest

from catalogue import load_catalogue
from orders import shopping_list


class ShoppingListTest(unittest.TestCase):
    def test_three_carts(self):
        catalogue = load_catalogue("data/small_catalogue.txt")
        wanted = {"plank": 21, "nail": 48, "rod": 6, "disc": 12}
        self.assertEqual(shopping_list(catalogue, "cart", 3), wanted)

    def test_bought_part(self):
        self.assertEqual(shopping_list({}, "nail", 5), {"nail": 5})

    def test_part_used_in_two_places(self):
        catalogue = {
            "top": {"left": 2, "right": 1},
            "left": {"pin": 3},
            "right": {"pin": 1, "left": 1},
        }
        self.assertEqual(shopping_list(catalogue, "top", 1), {"pin": 10})
