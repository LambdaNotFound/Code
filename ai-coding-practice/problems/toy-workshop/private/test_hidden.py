import random
import unittest

from orders import contains, shopping_list


def one_by_one(catalogue, toy):
    """Take a toy apart, one piece at a time."""
    pile, bought = [toy], {}
    while pile:
        thing = pile.pop()
        if thing in catalogue:
            pile.extend(part for part, n in catalogue[thing].items() for _ in range(n))
        else:
            bought[thing] = bought.get(thing, 0) + 1
    return bought


class HiddenTest(unittest.TestCase):
    def test_random_catalogues(self):
        rng = random.Random(7)
        for _ in range(300):
            names = [f"n{i}" for i in range(rng.randint(3, 8))]
            catalogue = {}
            for i, name in enumerate(names[:-2]):
                parts = rng.sample(names[i + 1 :], rng.randint(1, min(3, len(names) - i - 1)))
                catalogue[name] = {part: rng.randint(1, 2) for part in parts}
            wanted = one_by_one(catalogue, "n0")
            self.assertEqual(shopping_list(catalogue, "n0", 1), wanted, catalogue)
            self.assertEqual(shopping_list(catalogue, "n0", 4), {p: 4 * n for p, n in wanted.items()})
            for part in names[-2:]:
                self.assertEqual(contains(catalogue, "n0", part), part in wanted)

    def test_catalogue_is_left_alone(self):
        catalogue = {"a": {"b": 2}}
        shopping_list(catalogue, "a", 2)
        self.assertEqual(catalogue, {"a": {"b": 2}})
