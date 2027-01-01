"""A text with undo and redo."""


class Editor:
    def __init__(self):
        self.text = ""
        self.undo_steps = []
        self.redo_steps = []
        self.typing = False

    def type(self, letters):
        if not self.typing:
            self.undo_steps.append(self.text)
        self.typing = True
        self.redo_steps.clear()
        self.text += letters

    def delete(self, count):
        self.undo_steps.append(self.text)
        self.typing = False
        self.redo_steps.clear()
        self.text = self.text[: -int(count)]

    def undo(self):
        self.typing = False
        if self.undo_steps:
            self.redo_steps.append(self.text)
            self.text = self.undo_steps.pop()

    def redo(self):
        self.typing = False
        if self.redo_steps:
            self.undo_steps.append(self.text)
            self.text = self.redo_steps.pop()

    def save(self):
        self.undo_steps.clear()
        self.typing = False
