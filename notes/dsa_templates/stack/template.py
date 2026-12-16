"""Last-in-first-out processing: matching nested pairs, evaluating
expressions, and saving an outer context while an inner one is built.
Monotonic stacks are in ../mono_stack. A list is the stack.

Lines marked SLOT change from problem to problem.
"""

import operator


def is_valid(s: str) -> bool:
    """Every bracket closes the most recent open one. 20, 1249, 32, 921.

    >>> [is_valid(s) for s in ["()", "()[]{}", "(]", "([)]", "{[]}", "]"]]
    [True, True, False, False, True, False]
    """
    opener = {")": "(", "]": "[", "}": "{"}  # SLOT: the pairs
    stack: list[str] = []
    for ch in s:
        if ch not in opener:
            stack.append(ch)
        elif not stack or stack.pop() != opener[ch]:
            return False
    return not stack


def eval_rpn(tokens: list[str]) -> int:
    """Reverse Polish notation; the first pop is the right operand. 150.

    >>> eval_rpn(["2", "1", "+", "3", "*"]), eval_rpn(["4", "13", "5", "/", "+"])
    (9, 6)
    >>> eval_rpn(["10", "6", "9", "3", "+", "-11", "*", "/", "*", "17", "+", "5", "+"])
    22
    """
    ops = {
        "+": operator.add,
        "-": operator.sub,
        "*": operator.mul,
        "/": lambda a, b: int(a / b),  # truncate toward zero; // floors
    }
    stack: list[int] = []
    for t in tokens:
        if t in ops:
            b, a = stack.pop(), stack.pop()
            stack.append(ops[t](a, b))
        else:
            stack.append(int(t))
    return stack[0]


def calculate(s: str) -> int:
    """+ - * /, parentheses, spaces and unary minus; a term stack per level. 224, 227, 772.

    >>> [calculate(e) for e in ["1 + 1", " 2-1 + 2 ", "(1+(4+5+2)-3)+(6+8)"]]
    [2, 3, 23]
    >>> [calculate(e) for e in ["3+2*2", " 3/2 ", " 3+5 / 2 ", "2*(5+5*2)/3+(6/2+8)", "6-4/2"]]
    [7, 1, 5, 21, 4]
    >>> calculate("-(2+3)"), calculate("1-(     -2)")
    (-5, 3)
    """
    i = 0

    def evaluate() -> int:
        nonlocal i
        terms: list[int] = []
        num, op = 0, "+"  # op is the operator before num
        while i < len(s):
            ch = s[i]
            i += 1
            if ch.isdigit():
                num = num * 10 + int(ch)
            elif ch == "(":
                num = evaluate()
            if ch in "+-*/)" or i == len(s):
                match op:  # SLOT: operators and precedence
                    case "+":
                        terms.append(num)
                    case "-":
                        terms.append(-num)
                    case "*":
                        terms[-1] *= num
                    case "/":
                        terms[-1] = int(terms[-1] / num)  # truncate toward zero
                if ch == ")":
                    break
                num, op = 0, ch
        return sum(terms)

    return evaluate()


def decode_string(s: str) -> str:
    """Expand nested k[encoded] groups; '[' saves the outer context. 394, 726.

    >>> decode_string("3[a]2[bc]"), decode_string("3[a2[c]]"), decode_string("2[abc]3[cd]ef")
    ('aaabcbc', 'accaccacc', 'abcabccdcdcdef')
    """
    stack: list[tuple[list[str], int]] = []
    cur: list[str] = []
    k = 0
    for ch in s:
        if ch.isdigit():
            k = k * 10 + int(ch)
        elif ch == "[":
            stack.append((cur, k))
            cur, k = [], 0
        elif ch == "]":
            prefix, times = stack.pop()
            prefix.append("".join(cur) * times)  # SLOT: how a group closes
            cur = prefix
        else:
            cur.append(ch)
    return "".join(cur)
