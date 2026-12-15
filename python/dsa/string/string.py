"""
LeetCode string problems: string to integer (atoi), add binary, longest
palindrome, group anagrams, valid palindrome I, II and III, longest common
prefix, largest number, remove all adjacent duplicates in string, roman
to integer, string compression, add strings

translated from go/dsa/string/string.go
"""

from collections import Counter, defaultdict
from functools import cmp_to_key


class Solution:
    """
    8. String to Integer (atoi)

    Convert s to a 32-bit signed integer the way C's atoi does: skip
    leading spaces, read an optional sign, then read digits up to the first
    non-digit, clamping the result to [-2^31, 2^31 - 1].

    One pass in that order. The clamp is checked after every digit, so the
    value never grows far past 2^31.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/string/string.go
    """

    def myAtoi(self, s: str) -> int:
        s = s.lstrip(" ")  # only leading spaces: a later one ends the number
        sign = 1
        if s[:1] == "-":
            sign, s = -1, s[1:]
        elif s[:1] == "+":
            s = s[1:]

        res = 0
        for ch in s:
            if not "0" <= ch <= "9":
                break
            res = res * 10 + int(ch)
            if sign * res > 2**31 - 1:
                return 2**31 - 1
            if sign * res < -2**31:
                return -2**31
        return sign * res

    """
    67. Add Binary

    Return the sum of two binary strings as a binary string.

    Add from the last digit of each, as by hand: digit + digit + carry
    gives the result digit (sum % 2) and the next carry (sum // 2). Digits
    are written least significant first, then reversed once.

    Time: O(m + n)
    Space: O(m + n)
    translated from go/dsa/string/string.go
    """

    def addBinary(self, a: str, b: str) -> str:
        i, j = len(a) - 1, len(b) - 1
        out: list[str] = []
        carry = 0
        while i >= 0 or j >= 0 or carry:
            total = carry
            if i >= 0:
                total += int(a[i])
                i -= 1
            if j >= 0:
                total += int(b[j])
                j -= 1
            out.append(str(total % 2))
            carry = total // 2
        return "".join(reversed(out))

    """
    409. Longest Palindrome

    Given a string s which consists of lowercase or uppercase letters,
    return the length of the longest palindrome that can be built with
    those letters.

    A palindrome uses letters in pairs, one on each side, plus at most one
    unpaired letter in the middle. So take the even part of every count,
    and add 1 if any count is odd.

    Time: O(n)
    Space: O(1), at most 52 distinct letters
    translated from go/dsa/string/string.go
    """

    def longestPalindrome(self, s: str) -> int:
        res, has_odd = 0, False
        for v in Counter(s).values():
            res += v - v % 2  # take even part: v if even, v-1 if odd
            if v % 2:
                has_odd = True  # at least one odd freq char exists
        # place one odd char in the center
        return res + 1 if has_odd else res

    # longestPalindromeAlt pairs letters as they arrive: a letter's second copy
    # completes a pair worth 2 and leaves the set, so the letters still in it
    # at the end are unpaired, and one of them can sit in the middle.
    # Time: O(n)
    # Space: O(1)
    def longestPalindromeAlt(self, s: str) -> int:
        res = 0
        unpaired: set[str] = set()
        for ch in s:
            if ch in unpaired:
                res += 2
                unpaired.remove(ch)
            else:
                unpaired.add(ch)
        return res + 1 if unpaired else res

    """
    49. Group Anagrams

    Group the strings that are anagrams of each other.

    Anagrams sort to the same string, so the sorted string keys the group.

    Time: O(n·k log k) for n strings of length up to k
    Space: O(n·k)
    translated from go/dsa/string/string.go
    """

    def groupAnagrams(self, strs: list[str]) -> list[list[str]]:
        anagrams: defaultdict[str, list[str]] = defaultdict(list)
        for s in strs:
            anagrams[''.join(sorted(s))].append(s)
        return list(anagrams.values())

    """
    125. Valid Palindrome

    Return whether s reads the same both ways once lowercased and stripped
    of everything but letters and digits.

    Build that cleaned string, then compare it from both ends inward.

    Time: O(n)
    Space: O(n) for the cleaned copy
    translated from go/dsa/string/string.go
    """

    def isPalindrome(self, s: str) -> bool:
        cleaned = [ch for ch in s.lower() if ch.isalnum()]
        i, j = 0, len(cleaned) - 1
        while i < j:
            if cleaned[i] != cleaned[j]:
                return False
            i, j = i + 1, j - 1
        return True

    # isPalindromeTwoPointers skips the copy: a pointer from each end steps
    # over anything that isn't a letter or digit, and the two characters it
    # stops on must match, ignoring case. LeetCode's s is printable ASCII.
    # Time: O(n)
    # Space: O(1)
    def isPalindromeTwoPointers(self, s: str) -> bool:
        left, right = 0, len(s) - 1
        while left < right:
            if s[left].isalnum() and s[right].isalnum():
                if s[left].lower() != s[right].lower():
                    return False
                left, right = left + 1, right - 1
            elif not s[left].isalnum():
                left += 1
            else:
                right -= 1
        return True

    """
    680. Valid Palindrome II

    Given a string s, return true if the s can be palindrome after
    deleting at most one character from it.

    Match from both ends. The pairs before the first mismatch match
    whatever is deleted, and at the mismatch one of the two characters has
    to go: s is valid if s[l+1..r] or s[l..r-1] is a palindrome. Go checks
    substrings, which share s's memory; Python's slices would copy, so the
    check here takes indices.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/string/string.go
    """

    def validPalindrome(self, s: str) -> bool:
        def is_valid(i: int, j: int) -> bool:
            while i < j:
                if s[i] != s[j]:
                    return False
                i, j = i + 1, j - 1
            return True

        i, j = 0, len(s) - 1
        while i < j:
            if s[i] != s[j]:
                return is_valid(i + 1, j) or is_valid(i, j - 1)
            i, j = i + 1, j - 1
        return True

    """
    1216. Valid Palindrome III

    Return whether s can become a palindrome by deleting at most k
    characters.

    dp[l][r] is the fewest deletions that make s[l..r] a palindrome. Equal
    ends cost what the inside costs, dp[l+1][r-1]; otherwise one end goes,
    1 + min(dp[l+1][r], dp[l][r-1]). Filling l from the right needs only
    row l+1 (prev) and row l (cur). Entries left of the diagonal are never
    written and stay 0, the cost of an empty or one-letter string.

    Time: O(n²)
    Space: O(n)
    translated from go/dsa/string/string.go
    """

    def isValidPalindrome(self, s: str, k: int) -> bool:
        n = len(s)
        prev, cur = [0] * n, [0] * n  # rows l+1 and l
        for left in range(n - 2, -1, -1):
            for right in range(left + 1, n):
                if s[left] == s[right]:
                    cur[right] = prev[right - 1]
                else:
                    cur[right] = 1 + min(prev[right], cur[right - 1])
            prev, cur = cur, prev
        return prev[n - 1] <= k

    """
    14. Longest Common Prefix

    Return the longest prefix shared by every string in strs.

    Vertical scan: compare each position of strs[0] with the same position
    of every other string. The first mismatch, or the end of any string,
    ends the prefix.

    Time: O(S), S the total length of the strings
    Space: O(1)
    translated from go/dsa/string/string.go
    """

    def longestCommonPrefix(self, strs: list[str]) -> str:
        first = strs[0]
        for pos, ch in enumerate(first):
            for other in strs[1:]:
                if pos >= len(other) or other[pos] != ch:
                    return first[:pos]
        return first

    """
    179. Largest Number

    Arrange non-negative integers so that their concatenation is the
    largest number, and return it as a string.

    Sort the numbers as strings, a before b when a+b > b+a. That order is
    transitive, and in it no swap of neighbours makes the concatenation
    larger. If the first is "0", all are zero, and the answer is "0", not
    "00...".

    Time: O(n log n · L), L the most digits in a number
    Space: O(n·L)
    translated from go/dsa/string/string.go
    """

    def largestNumber(self, nums: list[int]) -> str:
        strs = [str(num) for num in nums]
        # a negative result puts a first
        strs.sort(key=cmp_to_key(lambda a, b: -1 if a + b > b + a else (1 if a + b < b + a else 0)))
        if strs[0] == "0":  # edge case: all zeros
            return "0"
        return "".join(strs)

    """
    1047. Remove All Adjacent Duplicates In String

    Repeatedly remove two adjacent equal letters until none are left, and
    return the result.

    Keep the letters that survive so far on a stack. A letter equal to the
    top cancels it; any other letter is pushed. Removing a pair lets its
    neighbours meet, as the new top then meets the next letter.

    Time: O(n)
    Space: O(n)
    translated from go/dsa/string/string.go
    """

    def removeDuplicates(self, s: str) -> str:
        stack: list[str] = []
        for ch in s:
            if stack and stack[-1] == ch:
                stack.pop()
            else:
                stack.append(ch)
        return "".join(stack)

    """
    13. Roman to Integer

    Convert a Roman numeral to an integer.

    Add each symbol's value, except that a symbol smaller than the one
    after it is subtracted, as the I in IV and the C in CM are.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/string/string.go
    """

    def romanToInt(self, s: str) -> int:
        to_int = {'I': 1, 'V': 5, 'X': 10, 'L': 50, 'C': 100, 'D': 500, 'M': 1000}
        res = 0
        for i, ch in enumerate(s):
            if i + 1 < len(s) and to_int[ch] < to_int[s[i + 1]]:
                res -= to_int[ch]
            else:
                res += to_int[ch]
        return res

    """
    443. String Compression

    Compress chars in place: each run of a repeated character becomes the
    character, followed by the run's length if it is more than 1. Return
    the new length.

    Input: chars = ["a","a","b","b","c","c","c"]
    Output: 6, chars = ["a","2","b","2","c","3"]

    Input: chars = ["a","b","b","b","b","b","b","b","b","b","b","b","b"]
    Output: 4, chars = ["a","b","1","2"]

    right scans to the end of each run and left writes its compressed form.
    A run of c characters writes 1 + (digits of c, if c > 1) <= c of them,
    so left never passes right.

    Time: O(n)
    Space: O(1)
    translated from go/dsa/string/string.go
    """

    def compress(self, chars: list[str]) -> int:
        left = right = 0
        while right < len(chars):
            ch = chars[right]
            count = 0
            while right < len(chars) and chars[right] == ch:
                right += 1
                count += 1

            chars[left] = ch
            left += 1
            if count > 1:
                for digit in str(count):
                    chars[left] = digit
                    left += 1
        return left

    """
    415. Add Strings

    Return the sum of two non-negative integers given as decimal strings,
    without converting them to integers.

    Add from the last digit of each, as by hand: digit + digit + carry
    gives the result digit (sum % 10) and the next carry (sum // 10).
    Digits are written least significant first, then reversed once.

    Time: O(m + n)
    Space: O(m + n)
    translated from go/dsa/string/string.go
    """

    def addStrings(self, num1: str, num2: str) -> str:
        m, n = len(num1) - 1, len(num2) - 1
        out: list[str] = []
        carry = 0
        while m >= 0 or n >= 0 or carry:
            d1 = d2 = 0
            if m >= 0:
                d1 = ord(num1[m]) - ord("0")
                m -= 1
            if n >= 0:
                d2 = ord(num2[n]) - ord("0")
                n -= 1
            total = d1 + d2 + carry
            carry = total // 10
            out.append(chr(ord("0") + total % 10))
        return "".join(reversed(out))
