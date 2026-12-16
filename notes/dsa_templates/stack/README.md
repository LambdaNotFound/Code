# Stack

Use it when the most recent unfinished thing is the one to finish next: nested brackets, expression evaluation, undo and backspace, collisions (735), adjacent-duplicate removal (1209), and saving an outer context while parsing an inner one. Nearest greater/smaller problems are in [mono_stack](../mono_stack/).

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Matching pairs | `IsValid` · `is_valid` | a closer must match the top | 20, 1249, 32, 921 |
| Postfix evaluation | `EvalRPN` · `eval_rpn` | operator pops right, then left | 150 |
| Infix calculator | `Calculate` · `calculate` | term stack per level; `(` recurses | 224, 227, 772 |
| Save the outer context | `DecodeString` · `decode_string` | `[` pushes (prefix, count); `]` pops and joins | 394 |

**The calculator in one line:** keep the operator *before* the current number. When the next operator (or `)` or the end) arrives, apply the pending one: `+` pushes `num`, `-` pushes `-num`, `*` and `/` fold into the top. The answer is the sum of the stack. Unary minus works because the pending operator starts as `+` with `num = 0`.

**Index stacks:** push indices, not characters, when the answer is a position or a length: 32 seeds the stack with `-1` as a base, and 1249 removes whatever indices are left at the end.

**Cost:** O(n) time and space; recursion depth equals the nesting depth.

**Pitfalls**
- Pop order: `b, a = pop(), pop()`, then `a op b`.
- Division truncates toward zero in Go and Rust; Python's `//` floors, so use `int(a / b)`.
- Multi-digit numbers: accumulate `num = num*10 + d` and apply only when a non-digit (or the end) arrives.
- An empty stack on a closer means unmatched; a non-empty stack at the end means unclosed.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/stack](../../../go/dsa/stack/)
