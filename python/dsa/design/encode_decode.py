"""
LeetCode design problems: encode and decode strings

translated from go/dsa/design/encode_decode.go
"""

"""
271. Encode and Decode Strings

Design an algorithm to encode a list of strings to a single string, and to
decode that string back to the original list. Strings may hold any of the
256 ASCII characters, so no character is safe as a plain delimiter.

Length prefix: each string becomes len + "#" + string. Decode reads digits
up to the first '#', then takes exactly len characters, so a '#' or digits
inside a string are never mistaken for a prefix.

Time: O(total length) for both
Space: O(total length)
translated from go/dsa/design/encode_decode.go
"""


class Codec:
    def encode(self, strs: list[str]) -> str:
        """Encodes a list of strings to a single string."""
        return "".join(f"{len(s)}#{s}" for s in strs)

    def decode(self, s: str) -> list[str]:
        """Decodes a single string to a list of strings."""
        strs: list[str] = []
        left = 0
        while left < len(s):
            right = s.index("#", left)
            length = int(s[left:right])
            strs.append(s[right + 1 : right + 1 + length])
            left = right + 1 + length
        return strs
