"""Runs a file of editor commands."""

from editor import Editor


def run_commands(path):
    """One command per line, such as "type ab" or "undo"."""
    editor = Editor()
    with open(path) as source:
        for line in source:
            name, *values = line.split()
            getattr(editor, name)(*values)
    return editor.text
