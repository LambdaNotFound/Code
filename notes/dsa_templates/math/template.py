"""Number theory: fast exponentiation (real and modular), GCD and LCM, and
the sieve of Eratosthenes.

The built-ins do all of this: pow(b, e, m), math.gcd, math.lcm (3.9+),
math.isqrt, math.comb. The handwritten versions are what interviews ask for.
Python ints never overflow, so the reduce-after-each-multiply step matters
for speed here, not correctness. Lines marked SLOT change from problem to
problem.
"""


def my_pow(x: float, n: int) -> float:
    """x ** n by binary exponentiation, O(log n). 50.

    >>> round(my_pow(2, 10), 5), round(my_pow(2.1, 3), 5), my_pow(2, -2)
    (1024.0, 9.261, 0.25)
    """
    if n < 0:
        x, n = 1 / x, -n
    result = 1.0
    while n:
        if n & 1:
            result *= x
        x *= x
        n >>= 1
    return result


def mod_pow(base: int, exp: int, m: int) -> int:
    """base ** exp % m in O(log exp); the built-in is pow(base, exp, m). 372, 1922.

    >>> mod_pow(2, 10, 1000), mod_pow(3, 200, 1_000_000_007) == pow(3, 200, 1_000_000_007), mod_pow(5, 0, 1)
    (24, True, 0)
    """
    result, base = 1 % m, base % m
    while exp:
        if exp & 1:
            result = result * base % m
        base = base * base % m
        exp >>= 1
    return result


def gcd(a: int, b: int) -> int:
    """Euclid: gcd(a, b) = gcd(b, a % b). 1071, 914, 365.

    >>> gcd(12, 18), gcd(7, 0), lcm(4, 6)
    (6, 7, 12)
    """
    while b:
        a, b = b, a % b
    return a


def lcm(a: int, b: int) -> int:
    """Least common multiple; divide first. 2413."""
    return a // gcd(a, b) * b


def sieve(n: int) -> list[bool]:
    """Which of 0..n are prime; cross out from p*p. O(n log log n). 204.

    >>> [i for i, p in enumerate(sieve(30)) if p]
    [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]
    """
    is_prime = [False, False] + [True] * (n - 1) if n >= 1 else [False] * (n + 1)
    for p in range(2, int(n**0.5) + 1):
        if is_prime[p]:
            is_prime[p * p :: p] = [False] * len(range(p * p, n + 1, p))  # slice assignment: one C-level step
    return is_prime
