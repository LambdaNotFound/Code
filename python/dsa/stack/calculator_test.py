"""
Unit tests for calculator.py — Basic Calculator I/II/III (LeetCode 224/227/772)
and the word-operator variant of 227
"""

import ast
import random

import pytest

from dsa.stack.calculator import Solution


CALC1_METHODS = ["calculate", "calculateRecursive", "calculate3"]


@pytest.mark.parametrize("method", CALC1_METHODS)
@pytest.mark.parametrize("s, want", [
    # LeetCode examples
    ("1 + 1",               2),
    (" 2-1 + 2 ",           3),
    ("(1+(4+5+2)-3)+(6+8)", 23),

    # Single number
    ("0",                   0),
    ("42",                  42),

    # Unary-style negation via subtraction from zero
    ("0-5",                 -5),

    # Nested parentheses
    ("((3))",               3),
    ("(1+(2+(3+(4+5))))",   15),

    # Subtraction only
    ("10-3-2",              5),

    # Mixed add/subtract, no parens
    ("1+2+3+4+5",           15),
    ("10-1-2-3",            4),

    # Parentheses change sign context
    ("3-(2+1)",             0),
    ("5-(3-1)",             3),
    ("(5-(3-1))+3",         6),

    # Leading/trailing spaces
    (" 100 ",               100),

    # from Test_calculate in go/dsa/stack/calculator_test.go
    ("   3   ",             3),
    ("((((1+2))))",         3),
    ("-(3 + 4)",            -7),
    ("-3 + 1",              -2),
    ("-(1-(2+3))",          4),
    ("1-(-2)",              3),
    ("1 - (5 - 2)",         -2),
    ("(1)-(2)-(3)",         -4),
    (" ( 7 -( 3 + (2 - 1) ) ) ", 3),
    ("12 + 34",             46),
])
def test_calculate(method, s, want):
    assert getattr(Solution(), method)(s) == want


CALC2_METHODS = ["calculate2", "calculate3"]


@pytest.mark.parametrize("method", CALC2_METHODS)
@pytest.mark.parametrize("s, want", [
    # LeetCode examples
    ("3+2*2",          7),
    (" 3/2 ",          1),
    (" 3+5 / 2 ",      5),

    # Single number
    ("42",             42),

    # Multiplication only
    ("2*3*4",          24),

    # Division truncates toward zero
    ("7/2",            3),
    ("14-3/2",         13),

    # Mixed precedence
    ("1+2*3-4/2",      5),
    ("2*3+4",          10),
    ("100*2+3",        203),

    # Left-to-right for equal precedence
    ("10-3-2",         5),
    ("6/2/3",          1),

    # from Test_calculate2 in go/dsa/stack/calculator_test.go
    ("10-6/3",         8),
    ("6*2/4",          3),
    ("14-3/2*4+5",     15),
    ("100/10/2",       5),
    ("3*2-10",         -4),
    ("1-7/2*3",        -8),
])
def test_calculate2(method, s, want):
    assert getattr(Solution(), method)(s) == want


@pytest.mark.parametrize("s, want", [
    # same cases as Test_calculate2Variant in go/dsa/stack/calculator_test.go
    ("3add2mul2", 7),
    ("3div2", 1),
    ("3add5div2", 5),
    ("2add3mul4", 14),
    ("10sub6div3", 8),
    ("6mul2div4", 3),
    ("14sub3div2mul4add5", 15),
    ("1add2", 3),
    ("5sub3", 2),
    ("4mul3", 12),
    ("10div3", 3),
    ("42", 42),
    (" 3 div 2 ", 1),
    (" 3add5 div 2 ", 5),
    ("1add2add3add4", 10),
    ("2mul3mul4", 24),
    ("100div10div2", 5),
    ("1sub5", -4),
    ("3mul2sub10", -4),
])
def test_calculate2Variant(s, want):
    assert Solution().calculate2Variant(s) == want


@pytest.mark.parametrize("s, want", [
    # LeetCode examples
    ("1+2",                              3),
    ("6-4/2",                            4),
    ("2*(5+5*2)/3+(6/2+8)",             21),
    ("(2+6*3+5-(3*14/7+2)*5)+3",       -12),

    # Single number
    ("0",                                0),

    # Nested parentheses with mixed ops
    ("(2+3)*4",                         20),
    ("10/(2+3)",                         2),
    ("2*(3+(4*5))",                     46),
    ("((2+3))*((4-1))",                 15),

    # Parens that cancel to subtraction
    ("5-(3-1)",                          3),
    ("3*(1+2)-4/(1+1)",                  7),

    # No parens — same as calc II
    ("3+2*2",                            7),
    (" 3/2 ",                            1),

    # from Test_calculate3 in go/dsa/stack/calculator_test.go
    ("2*(3+4)-1",                       13),
    ("8/2*3",                           12),
    ("(1-8)/2",                         -3),
    ("(1+2)*(3+(4*5))",                 69),
    ("100*2+50/5",                     210),
    ("10-3*4",                          -2),
])
def test_calculate3(s, want):
    assert Solution().calculate3(s) == want


# ---- oracle: Python's own parser ----

def eval_python(s: str):
    """Evaluate s with the ast module, whose precedence matches all three
    problems', truncating division toward zero. None marks a division by
    zero or a value outside 32 bits, which LeetCode rules out."""
    def ev(node):
        if isinstance(node, ast.Constant):
            return node.value
        if isinstance(node, ast.UnaryOp):  # only '-'
            v = ev(node.operand)
            return None if v is None else -v
        a, b = ev(node.left), ev(node.right)
        if a is None or b is None:
            return None
        op = type(node.op)
        if op is ast.Add:
            v = a + b
        elif op is ast.Sub:
            v = a - b
        elif op is ast.Mult:
            v = a * b
        else:
            if b == 0:
                return None
            v = abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1)
        return v if -2**31 <= v < 2**31 else None
    return ev(ast.parse(s.replace(" ", ""), mode="eval").body)


def gen_expr(rng: random.Random, ops: str, depth: int, unary: bool, spaces: bool) -> str:
    """Terms joined by ops, a term being a number or, while depth lasts, a
    parenthesized expression. With unary set, an expression may open with
    '-', as 224 allows."""
    def sp():
        return " " if spaces and rng.random() < 1 / 3 else ""

    out = "-" + sp() if unary and rng.random() < 0.25 else ""
    for i in range(rng.randint(1, 4)):
        if i:
            out += sp() + rng.choice(ops) + sp()
        if depth > 0 and rng.random() < 1 / 3:
            out += "(" + sp() + gen_expr(rng, ops, depth - 1, unary, spaces) + sp() + ")"
        else:
            out += str(rng.randrange(30))
    return out


WORDS = str.maketrans({"+": "add", "-": "sub", "*": "mul", "/": "div"})


def test_calculators_match_python_parser():
    rng = random.Random(1)
    sol = Solution()
    for _ in range(2000):
        e = gen_expr(rng, "+-", 3, True, True)
        want = eval_python(e)
        for method in CALC1_METHODS:
            assert getattr(sol, method)(e) == want, (method, e)

        e = gen_expr(rng, "+-*/", 0, False, True)
        want = eval_python(e)
        if want is not None:
            for method in CALC2_METHODS:
                assert getattr(sol, method)(e) == want, (method, e)
            assert sol.calculate2Variant(e.translate(WORDS)) == want, e

        e = gen_expr(rng, "+-*/", 3, False, False)
        want = eval_python(e)
        if want is not None:
            assert sol.calculate3(e) == want, e


def test_calculators_large_inputs():
    sol = Solution()
    # 224 at length 3·10^5: the deepest nesting, a long chain, and nesting
    # that flips the sign at every level: f(d) = 1 - f(d-1), f(0) = 1
    deep = "(" * 149999 + "1" + ")" * 149999
    chain = "1+" * 149999 + "1"
    flips = "1-(" * 74999 + "1" + ")" * 74999
    for method in ["calculate", "calculate3"]:
        f = getattr(sol, method)
        assert f(deep) == 1, method
        assert f(chain) == 150000, method
        assert f(flips) == 0, method
    # the recursive version only up to 300 levels: Python's limit is 1000
    assert sol.calculateRecursive("(" * 300 + "1" + ")" * 300) == 1
    assert sol.calculateRecursive("1-(" * 300 + "1" + ")" * 300) == 1
    assert sol.calculateRecursive(chain) == 150000

    # 227 at length 3·10^5
    for method in CALC2_METHODS:
        assert getattr(sol, method)("2*1+" * 74999 + "1") == 149999, method
        assert getattr(sol, method)("7/2-3+" * 49999 + "0") == 0, method
    assert sol.calculate2Variant("2mul1add" * 37499 + "1" + "add1" * 75000) == 149999

    # 772 at length 10^4
    assert sol.calculate3("1+(" * 2499 + "1" + ")" * 2499) == 2500
    assert sol.calculate3("(" * 4999 + "1" + ")" * 4999) == 1
    assert sol.calculate3("2*(" * 1666 + "1" + ")/2" * 1666) == 1
