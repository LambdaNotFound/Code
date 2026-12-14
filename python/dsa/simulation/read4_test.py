"""
Unit tests for read4.py — LeetCode 157 and 158, and the stateful buffer pattern
"""

import random
import string

import pytest

from dsa.simulation import read4 as module
from dsa.simulation.read4 import Read4, ReadBuffer, Result, Solution


class FakeFile:
    """Stands in for LeetCode's read4: reads text sequentially, at most 4
    characters per call, and counts the calls."""

    def __init__(self, text):
        self.text, self.pos, self.calls = text, 0, 0

    def read4(self, buf4):
        self.calls += 1
        chunk = self.text[self.pos:self.pos + 4]
        buf4[:len(chunk)] = chunk
        self.pos += len(chunk)
        return len(chunk)


def use_file(monkeypatch, text):
    fake = FakeFile(text)
    monkeypatch.setattr(module, "read4", fake.read4)
    return fake


def use_pages(monkeypatch, pages):
    """A paginated source over pages; page indices are the cursors."""
    def fetch_page(page):
        if page >= len(pages):
            return Result(None, [])
        return Result(page + 1 if page + 1 < len(pages) else None, pages[page])
    monkeypatch.setattr(module, "fetch_page", fetch_page)


def new_buf(n):
    """n characters plus 4 spare, all '#', to see writes past the count."""
    return ["#"] * (n + 4)


def assert_read(buf, got, want):
    assert got == len(want)
    assert "".join(buf[:got]) == want
    assert buf[got:] == ["#"] * (len(buf) - got), "wrote past the returned count"


@pytest.mark.parametrize("pages, requests, want", [
    # single page, fetch less than, exactly and more than available
    ([[1, 2, 3, 4, 5]], [3], [[1, 2, 3]]),
    ([[10, 20, 30]], [3], [[10, 20, 30]]),
    ([[7, 8]], [10], [[7, 8]]),
    # two pages, one fetch spanning both
    ([[1, 2, 3], [4, 5, 6]], [6], [[1, 2, 3, 4, 5, 6]]),
    # stop mid-page; the next fetch drains the rest and page 2
    ([[1, 2, 3], [4, 5, 6]], [2, 4], [[1, 2], [3, 4, 5, 6]]),
    # three pages, fetches crossing every boundary
    ([[10, 20], [30, 40], [50, 60]], [1, 3, 2], [[10], [20, 30, 40], [50, 60]]),
    # empty source
    ([], [5, 5], [[], []]),
    # fetch after exhaustion
    ([[1, 2]], [2, 3], [[1, 2], []]),
    # one item at a time across pages
    ([[1, 2], [3]], [1, 1, 1, 1], [[1], [2], [3], []]),
    # an empty page, then data
    ([[], [9, 8, 7]], [2], [[9, 8]]),
    # many small pages
    ([[1], [2], [3], [4], [5]], [5], [[1, 2, 3, 4, 5]]),
])
def test_read_buffer_fetch(monkeypatch, pages, requests, want):
    use_pages(monkeypatch, pages)
    rb = ReadBuffer()
    assert [rb.fetch(n) for n in requests] == want


@pytest.mark.parametrize("file, n, want", [
    ("abc", 3, "abc"),                   # exactly the file
    ("abcde", 3, "abc"),                 # less than the file
    ("abc", 6, "abc"),                   # more than the file
    ("abcd", 4, "abcd"),                 # one full read4 call
    ("abcdefgh", 8, "abcdefgh"),         # two full read4 calls
    ("abcdefghijkl", 10, "abcdefghij"),  # stop inside the third chunk
    ("", 5, ""),                         # empty file
    ("x", 1, "x"),
    ("abcdefghij", 1, "a"),              # the rest of the chunk is dropped
])
def test_read_157(monkeypatch, file, n, want):
    use_file(monkeypatch, file)
    buf = new_buf(n)
    got = Solution().read(buf, n)
    assert_read(buf, got, want)


@pytest.mark.parametrize("file, calls", [
    # LeetCode examples
    ("abc", [(1, "a"), (2, "bc"), (4, "")]),
    ("abc", [(4, "abc"), (1, "")]),
    # leftovers carry across a chunk boundary
    ("abcdefgh", [(3, "abc"), (5, "defgh")]),
    ("abcde", [(2, "ab"), (3, "cde")]),
    # many small reads
    ("abcdefghij", [(1, "a"), (1, "b"), (2, "cd"), (4, "efgh"), (4, "ij"), (1, "")]),
    # reads aligned to chunks
    ("abcdefgh", [(4, "abcd"), (4, "efgh"), (4, "")]),
    # more than the file every call
    ("hi", [(100, "hi"), (100, "")]),
    # empty file
    ("", [(5, ""), (5, "")]),
    ("z", [(1, "z"), (1, "")]),
    # one character at a time
    ("abcde", [(1, "a"), (1, "b"), (1, "c"), (1, "d"), (1, "e"), (1, "")]),
    # the leftover runs out, then end of file
    ("ab", [(1, "a"), (1, "b"), (1, "")]),
])
def test_read_158(monkeypatch, file, calls):
    use_file(monkeypatch, file)
    reader = Read4()
    for n, want in calls:
        buf = new_buf(n)
        got = reader.read(buf, n)
        assert_read(buf, got, want)


# Random checks and LeetCode-size inputs: the file holds 1 to 500 letters
# and digits; 157 has 1 <= n <= 1000, 158 up to 10 calls of n <= 500.

def random_file(rng, length):
    return "".join(rng.choice(string.ascii_letters + string.digits) for _ in range(length))


def test_read_157_matches_slicing(monkeypatch):
    rng = random.Random(157)
    for _ in range(500):
        file = random_file(rng, rng.randint(1, 500))
        n = rng.randint(1, 1000) if rng.random() < 0.5 else rng.randint(1, 12)
        fake = use_file(monkeypatch, file)
        buf = new_buf(n)
        got = Solution().read(buf, n)
        assert_read(buf, got, file[:n])
        # no more chunks than it needs: ceil(n/4), or up to the short last one
        assert fake.calls == min((n + 3) // 4, len(file) // 4 + 1)


def test_read_158_matches_slicing(monkeypatch):
    # More calls than LeetCode's 10, to cross more chunks.
    rng = random.Random(158)
    for _ in range(300):
        file = random_file(rng, rng.randint(1, 500))
        use_file(monkeypatch, file)
        reader, pos = Read4(), 0
        for _ in range(40):
            n = rng.randint(1, 500) if rng.random() < 1 / 3 else rng.randint(1, 9)
            buf = new_buf(n)
            got = reader.read(buf, n)
            assert_read(buf, got, file[pos:pos + n])
            pos += got


def test_read_buffer_matches_flattening(monkeypatch):
    rng = random.Random(159)
    for _ in range(500):
        pages = [[rng.randrange(100) for _ in range(rng.randrange(5))] for _ in range(rng.randrange(6))]
        flat = [x for page in pages for x in page]
        use_pages(monkeypatch, pages)
        rb, pos = ReadBuffer(), 0
        for _ in range(10):
            n = rng.randrange(7)
            assert rb.fetch(n) == flat[pos:pos + n], (pages, n)
            pos += min(n, len(flat) - pos)
