"""
LeetCode simulation problems: read N characters given read4, called once
and called multiple times; and the stateful buffer pattern they share

translated from go/dsa/simulation/read4.go
"""

from dataclasses import dataclass


# The read4 API is already defined for you: LeetCode's judge provides it.
# Tests replace it with one that reads from a string.
def read4(buf4: list[str]) -> int:
    """Copy up to the next 4 characters of the file into buf4; return how many."""
    return 0


class Solution:
    """
    157. Read N Characters Given Read4

    A file can only be read through read4, which copies the next 4
    characters (fewer at the end of the file) into buf4 and returns how
    many it copied. Implement read(buf, n): copy up to n characters into
    buf and return how many. read is called once.

    Call read4 until n characters are copied or it returns fewer than 4,
    the end of the file, copying at most n - chars_read from each chunk.
    Characters the last chunk holds past n are thrown away, which is fine
    for a single call; 158 has to keep them.

    Time: O(n)
    Space: O(1), the 4-character chunk
    translated from go/dsa/simulation/read4.go
    """

    def read(self, buf: list[str], n: int) -> int:
        buf4 = [""] * 4
        chars_read = 0

        while chars_read < n:
            count = read4(buf4)
            # copy min(count, n - chars_read) chars
            for ch in buf4[:min(count, n - chars_read)]:
                buf[chars_read] = ch
                chars_read += 1
            if count < 4:
                break  # EOF
        return chars_read


class Read4:
    """
    158. Read N Characters Given read4 II - Call Multiple Times

    The same read(buf, n), called many times on one file: each call
    continues where the last one stopped.

    read4 hands over 4 characters at a time, so a call can fetch more than
    it needs, and the rest belongs to the next call. Keep the chunk and how
    far into it we are between calls:
        1. drain the chunk left over from earlier first
        2. once it is empty, refill it with read4, stopping at end of file
    Copy through the chunk, never from read4 straight into buf, so nothing
    past n is lost. LeetCode names this class Solution too; it is Read4
    here, as in Go, so both fit in one module.

    Time: O(n) per call
    Space: O(1), the 4-character chunk
    translated from go/dsa/simulation/read4.go
    """

    def __init__(self):
        self.buffer = [""] * 4
        self.fetched_offset = 0
        self.read_offset = 0

    def read(self, buf: list[str], n: int) -> int:
        write_count = 0

        while write_count < n:
            if self.read_offset < self.fetched_offset:  # 1. drain the buffer first
                buf[write_count] = self.buffer[self.read_offset]
                write_count += 1
                self.read_offset += 1
            else:  # 2. buffer exhausted, refill it
                self.fetched_offset = read4(self.buffer)
                self.read_offset = 0

                if self.fetched_offset == 0:
                    break  # EOF

        return write_count


class ReadBuffer:
    """
    The Stateful Buffer Pattern; not a LeetCode problem

    "An external source delivers data in chunks I don't control, but my caller wants a different amount each time."
    158 is this pattern with read4 as the source; here the source is a
    paginated API, where fetch_page(cursor) returns one page of results and
    the cursor of the next page, or None after the last.

    state = {
        buf      # leftover from last external call
        cursor   # where are we in the external source
    }

    Get(n):
        1. drain buf first
        2. if still need more AND source not exhausted → fetch externally
        3. stage fetch into buf (never directly into result)
        4. repeat

    Time: O(n + pages fetched) per call
    Space: O(page size) for the staged page
    translated from go/dsa/simulation/read4.go (ReadBuffer)
    """

    def __init__(self):
        self.buffer: list[int] = []
        self.fetched_offset = 0
        self.read_offset = 0

        self.exhausted = False
        self.cursor = 0

    def fetch(self, num_result: int) -> list[int]:
        result = []

        while len(result) < num_result:
            if self.read_offset < self.fetched_offset:  # 1. drain buffer first
                result.append(self.buffer[self.read_offset])
                self.read_offset += 1
            else:  # 2. buffer exhausted, refill
                if self.exhausted:
                    break

                res = fetch_page(self.cursor)
                if res.next_page is None:
                    self.exhausted = True
                else:
                    self.cursor = res.next_page
                # 3. stage fetch into buf (never directly into result)
                self.buffer = res.results
                self.fetched_offset = len(res.results)
                self.read_offset = 0

        return result


@dataclass
class Result:
    next_page: int | None
    results: list[int]


def fetch_page(page: int) -> Result:
    """The paginated source ReadBuffer reads from; tests replace it."""
    return Result(None, [])
