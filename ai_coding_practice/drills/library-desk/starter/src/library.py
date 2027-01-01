"""Who has which book, and who waits for it."""

from collections import deque

LIMIT = 2


class Library:
    def __init__(self, titles):
        self.holder = {title: None for title in titles}
        self.queues = {title: deque() for title in titles}

    def loans(self, member):
        return list(self.holder.values()).count(member)

    def lend(self, title, member):
        """Lend the book, or put the member in its queue."""
        if self.holder[title] is None and self.loans(member) < LIMIT:
            self.holder[title] = member
        else:
            self.queues[title].append(member)

    def take_back(self, title):
        """Take the book back and pass it on to somebody in the queue."""
        self.holder[title] = None
        queue = self.queues[title]
        for _ in range(len(queue)):
            member = queue.popleft()
            if self.loans(member) < LIMIT:
                self.holder[title] = member
                return
            queue.append(member)
