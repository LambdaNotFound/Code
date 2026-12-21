class Solution:
    """
    9. Palindrome Number

    Return whether x reads the same backward, without converting it to a string.

    Move digits from the end of x to reversed_half until it is at least as large
    as what is left, which happens at the middle.

        x = 1221: 1221|0 -> 122|1 -> 12|12, equal
        x = 12321: 12321|0 -> 1232|1 -> 123|12 -> 12|123, equal without the 3

    Time: O(log x), one step per digit
    Space: O(1)
    """
    def isPalindrome(self, x: int) -> bool:
        # A trailing zero would need a leading one, which only 0 itself has.
        if x < 0 or (x % 10 == 0 and x != 0):
            return False
        reversed_half = 0
        while x > reversed_half:
            x, digit = divmod(x, 10)
            reversed_half = reversed_half * 10 + digit
        # With an odd digit count, the middle digit ends reversed_half.
        return x == reversed_half or x == reversed_half // 10
