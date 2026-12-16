"""String techniques that are not windows, tries or DP: expanding around
palindrome centres, two pointers with a skip, digit-by-digit arithmetic,
parsing with clamping, in-place run-length writing, and sorting by a
concatenation order.

Python strings are immutable: build with a list and "".join, never += in a
loop. Lines marked SLOT change from problem to problem.
"""

from functools import cmp_to_key


def longest_palindrome(s: str) -> str:
    """Longest palindromic substring by expanding each of 2n-1 centres. 5, 647.

    >>> longest_palindrome("babad"), longest_palindrome("cbbd"), longest_palindrome("a")
    ('bab', 'bb', 'a')
    """
    start = length = 0
    for center in range(2 * len(s) - 1):
        lo, hi = center // 2, (center + 1) // 2  # lo == hi for odd lengths
        while lo >= 0 and hi < len(s) and s[lo] == s[hi]:
            lo, hi = lo - 1, hi + 1
        if hi - lo - 1 > length:  # SLOT: what to do with each palindrome
            start, length = lo + 1, hi - lo - 1
    return s[start : start + length]


def valid_palindrome(s: str) -> bool:
    """Palindrome after deleting at most one char; try both skips once. 680, 125.

    >>> valid_palindrome("aba"), valid_palindrome("abca"), valid_palindrome("abc"), valid_palindrome("deeee")
    (True, True, False, True)
    """

    def is_pal(lo: int, hi: int) -> bool:
        return all(s[lo + k] == s[hi - k] for k in range((hi - lo + 1) // 2))

    lo, hi = 0, len(s) - 1
    while lo < hi:
        if s[lo] != s[hi]:
            return is_pal(lo + 1, hi) or is_pal(lo, hi - 1)  # SLOT: the skips allowed
        lo, hi = lo + 1, hi - 1
    return True


def add_strings(a: str, b: str, base: int = 10) -> str:
    """Add digit strings in any base, last digit first, with a carry. 415, 67, 2, 445.

    >>> add_strings("11", "123"), add_strings("456", "77"), add_strings("0", "0")
    ('134', '533', '0')
    >>> add_strings("11", "1", 2), add_strings("1010", "1011", 2)
    ('100', '10101')
    """
    out = []
    i, j, carry = len(a) - 1, len(b) - 1, 0
    while i >= 0 or j >= 0 or carry:
        total = carry
        if i >= 0:
            total += int(a[i])
        if j >= 0:
            total += int(b[j])
        carry, digit = divmod(total, base)
        out.append(str(digit))
        i, j = i - 1, j - 1
    return "".join(reversed(out))


def my_atoi(s: str) -> int:
    """C-style atoi clamped to int32: spaces, one sign, digits. 8.

    >>> [my_atoi(t) for t in ["42", "   -042", "1337c0d3", "0-1", "words and 987"]]
    [42, -42, 1337, 0, 0]
    >>> [my_atoi(t) for t in ["-91283472332", "2147483648", "+-12", ""]]
    [-2147483648, 2147483647, 0, 0]
    """
    s = s.lstrip(" ")
    sign = -1 if s[:1] == "-" else 1
    if s[:1] in ("+", "-"):
        s = s[1:]
    n = 0
    for ch in s:
        if not ch.isdigit():  # isdigit also accepts other Unicode digits; inputs are ASCII
            break
        n = n * 10 + int(ch)
    # Python ints don't overflow, so clamp once at the end.
    return max(-(2**31), min(2**31 - 1, sign * n))


def compress(chars: list[str]) -> int:
    """Run-length encode in place with read/write pointers; return the length. 443.

    >>> for t in ["aabbccc", "a", "abbbbbbbbbbbb"]:
    ...     chars = list(t)
    ...     n = compress(chars)
    ...     print(n, "".join(chars[:n]))
    6 a2b2c3
    1 a
    4 ab12
    """
    write = read = 0
    while read < len(chars):
        ch, start = chars[read], read
        while read < len(chars) and chars[read] == ch:
            read += 1
        chars[write] = ch
        write += 1
        if (run := read - start) > 1:  # SLOT: what a run writes
            digits = str(run)
            chars[write : write + len(digits)] = digits
            write += len(digits)
    return write


def largest_number(nums: list[int]) -> str:
    """Largest number from the list: a before b when a+b > b+a. 179.

    >>> largest_number([10, 2]), largest_number([3, 30, 34, 5, 9]), largest_number([0, 0])
    ('210', '9534330', '0')
    """
    strs = sorted(
        map(str, nums),
        key=cmp_to_key(lambda a, b: (a + b < b + a) - (a + b > b + a)),  # SLOT: pairwise order
    )
    return "0" if strs[0] == "0" else "".join(strs)
