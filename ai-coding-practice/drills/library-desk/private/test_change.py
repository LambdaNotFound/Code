import unittest

from library import Library


class ChangeTest(unittest.TestCase):
    def test_waiting_member_gets_the_free_book(self):
        library = Library(["atlas", "novel", "poems"])
        library.lend("poems", "bob")
        for title in ("atlas", "novel", "poems"):
            library.lend(title, "ann")
        library.take_back("poems")
        self.assertIsNone(library.holder["poems"])
        library.take_back("atlas")
        self.assertEqual(library.holder, {"atlas": None, "novel": "ann", "poems": "ann"})
