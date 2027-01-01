import unittest

from editor import Editor


class ChangeTest(unittest.TestCase):
    def test_undo_stops_at_the_save(self):
        editor = Editor()
        editor.type("ab")
        editor.save()
        editor.type("cd")
        editor.undo()
        self.assertEqual(editor.text, "ab")
        editor.undo()
        self.assertEqual(editor.text, "ab")
