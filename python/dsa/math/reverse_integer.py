class Solution:
    """
    7. Reverse Integer

    Reverse the digits of a signed 32-bit integer, or return 0 if the result
    doesn't fit in one. 64-bit integers are not allowed.

    Move the last digit of x to the end of the result until x runs out. Python's
    % and // round down rather than toward zero (-123 % 10 is 7), so the sign is
    set aside first.

    Time: O(log x), one step per digit
    Space: O(1)
    """
    def reverse(self, x: int) -> int:
        negative = x < 0
        x = abs(x)
        limit = 2**31 - 1

        result = 0
        while x:
            # Would result * 10 leave the 32-bit range? Adding the digit can't:
            # when result is exactly limit // 10, this is the tenth digit, which
            # is x's first, and a 32-bit x with ten digits starts with 1 or 2.
            if result > limit // 10:
                return 0
            x, digit = divmod(x, 10)
            result = result * 10 + digit
        return -result if negative else result
