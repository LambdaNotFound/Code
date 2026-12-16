//! Last-in-first-out processing: matching nested pairs, evaluating
//! expressions, and saving an outer context while an inner one is built.
//! Monotonic stacks are in ../mono_stack. A `Vec` is the stack.
//!
//! Lines marked SLOT change from problem to problem.

/// Every bracket closes the most recent open one. 20, 1249, 32, 921.
pub fn is_valid(s: &str) -> bool {
    let mut stack = Vec::with_capacity(s.len());
    for c in s.bytes() {
        let open = match c {
            b')' => b'(', // SLOT: the pairs
            b']' => b'[',
            b'}' => b'{',
            _ => {
                stack.push(c);
                continue;
            }
        };
        if stack.pop() != Some(open) {
            return false;
        }
    }
    stack.is_empty()
}

/// Reverse Polish notation; the first pop is the right operand. Rust's `/`
/// truncates toward zero, as the problem asks. 150.
pub fn eval_rpn(tokens: &[&str]) -> i32 {
    let mut stack: Vec<i32> = Vec::with_capacity(tokens.len());
    for &t in tokens {
        let op: fn(i32, i32) -> i32 = match t {
            "+" => |a, b| a + b,
            "-" => |a, b| a - b,
            "*" => |a, b| a * b,
            "/" => |a, b| a / b,
            _ => {
                stack.push(t.parse().expect("a valid integer"));
                continue;
            }
        };
        let b = stack.pop().expect("two operands");
        let a = stack.pop().expect("two operands");
        stack.push(op(a, b));
    }
    stack[0]
}

/// Evaluates `+ - * /` with parentheses, spaces and unary minus, using a
/// term stack per level. The recursion shares a cursor. 224, 227, 772.
pub fn calculate(s: &str) -> i32 {
    fn eval(s: &[u8], i: &mut usize) -> i32 {
        let mut terms: Vec<i32> = Vec::new();
        let (mut num, mut op) = (0, b'+'); // op is the operator before num
        while *i < s.len() {
            let c = s[*i];
            *i += 1;
            if c.is_ascii_digit() {
                num = num * 10 + i32::from(c - b'0');
            } else if c == b'(' {
                num = eval(s, i);
            }
            if matches!(c, b'+' | b'-' | b'*' | b'/' | b')') || *i == s.len() {
                match op {
                    // SLOT: operators and precedence
                    b'+' => terms.push(num),
                    b'-' => terms.push(-num),
                    b'*' => *terms.last_mut().expect("a left operand") *= num,
                    b'/' => *terms.last_mut().expect("a left operand") /= num,
                    _ => unreachable!(),
                }
                if c == b')' {
                    break;
                }
                (num, op) = (0, c);
            }
        }
        terms.iter().sum()
    }
    eval(s.as_bytes(), &mut 0)
}

/// Expand nested k[encoded] groups; '[' saves the outer context. 394, 726.
pub fn decode_string(s: &str) -> String {
    let mut stack: Vec<(String, usize)> = Vec::new();
    let mut cur = String::new();
    let mut k = 0;
    for c in s.chars() {
        match c {
            '0'..='9' => k = k * 10 + c.to_digit(10).unwrap() as usize,
            '[' => {
                stack.push((std::mem::take(&mut cur), k));
                k = 0;
            }
            ']' => {
                let (mut prefix, times) = stack.pop().expect("balanced brackets");
                prefix.push_str(&cur.repeat(times)); // SLOT: how a group closes
                cur = prefix;
            }
            _ => cur.push(c),
        }
    }
    cur
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brackets() {
        let got: Vec<bool> = ["()", "()[]{}", "(]", "([)]", "{[]}", "]"]
            .map(is_valid)
            .to_vec();
        assert_eq!(got, [true, true, false, false, true, false]);
    }

    #[test]
    fn rpn() {
        assert_eq!(eval_rpn(&["2", "1", "+", "3", "*"]), 9);
        assert_eq!(eval_rpn(&["4", "13", "5", "/", "+"]), 6);
        let long = [
            "10", "6", "9", "3", "+", "-11", "*", "/", "*", "17", "+", "5", "+",
        ];
        assert_eq!(eval_rpn(&long), 22);
    }

    #[test]
    fn calculator() {
        let cases = [
            ("1 + 1", 2),
            (" 2-1 + 2 ", 3),
            ("(1+(4+5+2)-3)+(6+8)", 23),
            ("3+2*2", 7),
            (" 3/2 ", 1),
            (" 3+5 / 2 ", 5),
            ("2*(5+5*2)/3+(6/2+8)", 21),
            ("6-4/2", 4),
            ("-(2+3)", -5),
            ("1-(     -2)", 3),
        ];
        for (expr, want) in cases {
            assert_eq!(calculate(expr), want, "{expr}");
        }
    }

    #[test]
    fn decode() {
        assert_eq!(decode_string("3[a]2[bc]"), "aaabcbc");
        assert_eq!(decode_string("3[a2[c]]"), "accaccacc");
        assert_eq!(decode_string("2[abc]3[cd]ef"), "abcabccdcdcdef");
    }
}
