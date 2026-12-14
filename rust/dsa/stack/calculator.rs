//! LeetCode calculator problems: basic calculator I, II and III, plus a
//! variant of II with operators spelled as words

pub struct Solution;

impl Solution {
    /**
     * 224. Basic Calculator
     *
     * Evaluate s, made of non-negative integers, '+', '-', parentheses and
     * spaces. '-' can also negate ("-1", "-(2 + 3)"); '+' cannot.
     *
     * Input: s = "1 + 1"
     * Output: 2
     * Input: s = " 2-1 + 2 "
     * Output: 3
     * Input: s = "(1+(4+5+2)-3)+(6+8)"
     * Output: 23
     *
     * With only + and -, the value of a group is a running sum. Before each
     * '(', push the sum so far and the sign in front of the '(', then start a
     * fresh sum; at ')', pop them and fold the inner sum in:
     * result = outerResult + outerSign * result. A unary '-' works because
     * the sum starts at 0.
     *
     * Time: O(n)
     * Space: O(n), two entries per open '('
     * translated from go/dsa/stack/calculator.go
     */
    pub fn calculate(s: String) -> i32 {
        let mut stack: Vec<i64> = Vec::new(); // stores result + sign before each '('
        let (mut result, mut current_number, mut pending_sign) = (0i64, 0i64, 1i64);
        for c in s.bytes() {
            match c {
                b'0'..=b'9' => current_number = current_number * 10 + (c - b'0') as i64,
                b'+' | b'-' => {
                    result += pending_sign * current_number; // commit current number
                    current_number = 0;
                    pending_sign = if c == b'+' { 1 } else { -1 };
                }
                b'(' => {
                    stack.push(result);
                    stack.push(pending_sign);
                    (result, pending_sign) = (0, 1); // start fresh inside parens
                }
                b')' => {
                    result += pending_sign * current_number; // commit last number in parens
                    current_number = 0;

                    let outer_sign = stack.pop().unwrap(); // restore outer context
                    let outer_result = stack.pop().unwrap();
                    result = outer_result + outer_sign * result;
                }
                _ => {} // spaces
            }
        }
        (result + pending_sign * current_number) as i32
    }

    // calculate_recursive: recursive descent. A '(' evaluates its group by a
    // recursive call, which returns at the matching ')', and the group's value
    // is used as the current number. It is Go's calculate3 parser without '*'
    // and '/'. LeetCode's inputs can nest about 150,000 deep, past what a
    // thread's stack holds, so calculate above is the one to submit; the tests
    // stop at 2000 levels.
    // Time: O(n)
    // Space: O(n), a call per open '('
    pub fn calculate_recursive(s: String) -> i32 {
        fn parse(s: &[u8], pos: &mut usize) -> i64 {
            let mut stack: Vec<i64> = Vec::new();
            let (mut current_number, mut pending_sign) = (0i64, 1i64);
            while *pos < s.len() {
                let c = s[*pos];
                *pos += 1;

                if c.is_ascii_digit() {
                    current_number = current_number * 10 + (c - b'0') as i64;
                }
                if c == b'(' {
                    current_number = parse(s, pos);
                }
                if *pos == s.len() || matches!(c, b'+' | b'-' | b')') {
                    stack.push(pending_sign * current_number);
                    if c == b')' {
                        break;
                    }
                    current_number = 0;
                    match c {
                        b'+' => pending_sign = 1,
                        b'-' => pending_sign = -1,
                        _ => {}
                    }
                }
            }
            stack.iter().sum()
        }

        let s: Vec<u8> = s.bytes().filter(|&c| c != b' ').collect();
        parse(&s, &mut 0) as i32
    }

    /**
     * 227. Basic Calculator II
     *
     * Evaluate s, made of non-negative integers, '+', '-', '*', '/' and
     * spaces, with no parentheses. Division truncates toward zero.
     *
     * Input: s = "3+2*2"
     * Output: 7
     *
     * Keep the operator in front of the current number. When the number
     * ends, apply it: + and - push the number (negated for -), so the stack
     * holds the terms of a sum, while * and / combine the number with the top
     * term at once, which gives them precedence. The answer is the stack's
     * sum.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/stack/calculator.go
     */
    pub fn calculate2(s: String) -> i32 {
        let s: Vec<u8> = s.bytes().filter(|&c| c != b' ').collect();

        let mut stack: Vec<i64> = Vec::new();
        let (mut current_number, mut pending_sign) = (0i64, b'+');
        for (i, &c) in s.iter().enumerate() {
            if c.is_ascii_digit() {
                current_number = current_number * 10 + (c - b'0') as i64;
            }
            if i == s.len() - 1 || matches!(c, b'+' | b'-' | b'*' | b'/') {
                match pending_sign {
                    b'+' => stack.push(current_number),
                    b'-' => stack.push(-current_number),
                    b'*' => *stack.last_mut().unwrap() *= current_number,
                    _ => *stack.last_mut().unwrap() /= current_number, // truncates, like Go's /
                }
                current_number = 0;
                pending_sign = c;
            }
        }

        stack.iter().sum::<i64>() as i32
    }

    /**
     * 227. Basic Calculator II variant
     *
     * The same, with the operators spelled as words: add, sub, mul, div.
     *
     * Input: s = "3add2mul2"
     * Output: 7
     *
     * Letters collect in cur_op until they spell an operator, which then
     * acts as the operator character does in calculate2.
     *
     * Time: O(n)
     * Space: O(n)
     * translated from go/dsa/stack/calculator.go
     */
    pub fn calculate2_variant(s: String) -> i32 {
        let s: Vec<u8> = s.bytes().filter(|&c| c != b' ').collect();

        let mut stack: Vec<i64> = Vec::new();
        let (mut num, mut pre_op, mut cur_op) = (0i64, String::from("add"), String::new());
        for (i, &c) in s.iter().enumerate() {
            if c.is_ascii_digit() {
                num = num * 10 + (c - b'0') as i64;
            } else {
                cur_op.push(c as char);
            }

            if i == s.len() - 1 || matches!(cur_op.as_str(), "add" | "sub" | "mul" | "div") {
                match pre_op.as_str() {
                    "add" => stack.push(num),
                    "sub" => stack.push(-num),
                    "mul" => *stack.last_mut().unwrap() *= num,
                    "div" => *stack.last_mut().unwrap() /= num,
                    _ => {}
                }
                num = 0;
                pre_op = std::mem::take(&mut cur_op);
            }
        }

        stack.iter().sum::<i64>() as i32
    }

    /**
     * 772. Basic Calculator III
     *
     * Evaluate s, made of non-negative integers, '+', '-', '*', '/' and
     * parentheses. Division truncates toward zero.
     *
     * Input:  "1+1"
     * Output: 2
     *
     * Input:  "6-4/2"
     * Output: 4
     *
     * Input:  "2*(5+5*2)/3+(6/2+8)"
     * Output: 21
     *
     * Input:  "(2+6*3+5-(3*14/7+2)*5)+3"
     * Output: -12
     *
     * 227's stack, with a frame per open parenthesis. Go recurses at each
     * '('; LeetCode's 10^4 characters allow 5000 levels, about half of what a
     * 2 MiB test thread holds in a debug build, so as in the Python
     * translation a '(' parks the outer stack and the operator in front of
     * the '(' on frames and starts a fresh stack. A ')' sums the group, makes
     * that sum the current number, and restores the outer stack and
     * operator. This also solves 227, and 224, where a leading '-' commits a
     * 0 before it.
     *
     * Time: O(n)
     * Space: O(n), one frame per open '('
     * translated from go/dsa/stack/calculator.go
     */
    pub fn calculate3(s: String) -> i32 {
        fn apply(stack: &mut Vec<i64>, op: u8, num: i64) {
            match op {
                b'+' => stack.push(num),
                b'-' => stack.push(-num),
                b'*' => *stack.last_mut().unwrap() *= num,
                _ => *stack.last_mut().unwrap() /= num, // truncates, like Go's /
            }
        }

        let mut frames: Vec<(Vec<i64>, u8)> = Vec::new(); // (outer stack, op before '(')
        let mut stack: Vec<i64> = Vec::new();
        let (mut num, mut op) = (0i64, b'+');
        for c in s.bytes() {
            match c {
                b'0'..=b'9' => num = num * 10 + (c - b'0') as i64,
                b'(' => {
                    frames.push((std::mem::take(&mut stack), op));
                    op = b'+';
                }
                b')' => {
                    apply(&mut stack, op, num);
                    num = stack.iter().sum(); // the group's value is the next number
                    (stack, op) = frames.pop().unwrap();
                }
                b' ' => {}
                _ => {
                    // an operator commits the number in front of it
                    apply(&mut stack, op, num);
                    (num, op) = (0, c);
                }
            }
        }
        apply(&mut stack, op, num);
        stack.iter().sum::<i64>() as i32
    }
}

/**
 * Tests: Go's cases from go/dsa/stack/calculator_test.go, checks against a
 * grammar-based parser written here, and LeetCode's largest inputs.
 */
#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::stack::stack::tests::Rng;

    type Calc = fn(String) -> i32;
    const CALC1: [(&str, Calc); 3] = [
        ("calculate", Solution::calculate),
        ("calculate_recursive", Solution::calculate_recursive),
        ("calculate3", Solution::calculate3),
    ];
    const CALC2: [(&str, Calc); 2] = [
        ("calculate2", Solution::calculate2),
        ("calculate3", Solution::calculate3),
    ];

    #[test]
    fn calculate() {
        let cases = [
            ("1 + 1", 2),
            ("2 - 1", 1),
            ("2 - 1 + 2", 3),
            ("42", 42),
            ("   3   ", 3),
            ("(1 + 1)", 2),
            ("(1+(4+5+2)-3)+(6+8)", 23),
            ("((((1+2))))", 3),
            ("((2))", 2),
            ("-(3 + 4)", -7),
            ("-3 + 1", -2),
            ("-(1-(2+3))", 4),
            ("1-(-2)", 3),
            ("0", 0),
            ("1 - 5", -4),
            ("1 - (5 - 2)", -2),
            ("(1)-(2)-(3)", -4),
            (" 2-   1 +   2 ", 3),
            (" ( 7 -( 3 + (2 - 1) ) ) ", 3),
            ("100 - 99", 1),
            ("12 + 34", 46),
        ];
        for (s, want) in cases {
            for (name, f) in CALC1 {
                assert_eq!(f(s.to_string()), want, "{name} {s:?}");
            }
        }
    }

    #[test]
    fn calculate2() {
        let cases = [
            ("3+2*2", 7),
            ("3/2", 1),
            ("3+5/2", 5),
            ("2+3*4", 14),
            ("10-6/3", 8),
            ("6*2/4", 3),
            ("14-3/2*4+5", 15),
            ("1+2", 3),
            ("5-3", 2),
            ("4*3", 12),
            ("10/3", 3),
            ("42", 42),
            (" 3 / 2 ", 1),
            (" 3+5 / 2 ", 5),
            ("1+2+3+4", 10),
            ("2*3*4", 24),
            ("100/10/2", 5),
            ("1-5", -4),
            ("3*2-10", -4),
            ("1-7/2*3", -8),
        ];
        for (s, want) in cases {
            for (name, f) in CALC2 {
                assert_eq!(f(s.to_string()), want, "{name} {s:?}");
            }
        }
    }

    #[test]
    fn calculate2_variant() {
        let cases = [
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
        ];
        for (s, want) in cases {
            assert_eq!(Solution::calculate2_variant(s.to_string()), want, "{s:?}");
        }
    }

    #[test]
    fn calculate3() {
        let cases = [
            ("1+1", 2),
            ("6-4/2", 4),
            ("2*(5+5*2)/3+(6/2+8)", 21),
            ("(2+6*3+5-(3*14/7+2)*5)+3", -12),
            ("2*(3+4)-1", 13),
            ("2+3*4", 14),
            ("10-6/3", 8),
            ("6*2/4", 3),
            ("8/2*3", 12),
            ("(1+2)*3", 9),
            ("(2+3)*(4+5)", 45),
            ("10/(2+3)", 2),
            ("((1+2))", 3),
            ("((3+2)*2)", 10),
            ("(1-8)/2", -3),
            ("(1+2)*(3+(4*5))", 69),
            ("(10-3)*2", 14),
            ("(10/2)+3", 8),
            ("7/2", 3),
            ("10/2", 5),
            ("100/10/2", 5),
            ("5", 5),
            ("1+2", 3),
            ("4*3", 12),
            ("10/3", 3),
            ("1-5", -4),
            ("10-3*4", -2),
            ("3-3", 0),
            ("100*2+50/5", 210),
            ("(100+200)*3", 900),
            ("1+2+3+4", 10),
            ("1*2*3*4", 24),
            ("10-1-2-3", 4),
        ];
        for (s, want) in cases {
            assert_eq!(Solution::calculate3(s.to_string()), want, "{s:?}");
        }
    }

    // ---- oracle: a grammar-based parser ----
    //
    //   expr   := ['-'] term (('+' | '-') term)*
    //   term   := factor (('*' | '/') factor)*
    //   factor := number | '(' expr ')'
    //
    // None marks a division by zero or a value outside 32 bits, which
    // LeetCode rules out.

    struct Grammar<'a> {
        s: &'a [u8],
        pos: usize,
    }

    impl Grammar<'_> {
        fn eval(s: &str) -> Option<i64> {
            let s: Vec<u8> = s.bytes().filter(|&c| c != b' ').collect();
            Grammar { s: &s, pos: 0 }.expr()
        }

        fn peek(&self) -> Option<u8> {
            self.s.get(self.pos).copied()
        }

        fn fits(v: i64) -> Option<i64> {
            i32::try_from(v).ok().map(i64::from)
        }

        fn expr(&mut self) -> Option<i64> {
            let negate = self.peek() == Some(b'-');
            if negate {
                self.pos += 1;
            }
            let mut v = self.term()?;
            if negate {
                v = -v;
            }
            while let Some(op @ (b'+' | b'-')) = self.peek() {
                self.pos += 1;
                let t = self.term()?;
                v = Self::fits(if op == b'+' { v + t } else { v - t })?;
            }
            Some(v)
        }

        fn term(&mut self) -> Option<i64> {
            let mut v = self.factor()?;
            while let Some(op @ (b'*' | b'/')) = self.peek() {
                self.pos += 1;
                let f = self.factor()?;
                v = Self::fits(if op == b'*' {
                    v * f
                } else if f == 0 {
                    return None;
                } else {
                    v / f
                })?;
            }
            Some(v)
        }

        fn factor(&mut self) -> Option<i64> {
            if self.peek() == Some(b'(') {
                self.pos += 1;
                let v = self.expr();
                self.pos += 1; // ')'
                return v;
            }
            let start = self.pos;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
            std::str::from_utf8(&self.s[start..self.pos])
                .ok()?
                .parse()
                .ok()
        }
    }

    /// terms joined by ops, a term being a number or, while depth lasts, a
    /// parenthesized expression; with unary set, an expression may open
    /// with '-', as 224 allows
    fn gen_expr(rng: &mut Rng, ops: &[u8], depth: u32, unary: bool, spaces: bool) -> String {
        let sp = |rng: &mut Rng| if spaces && rng.below(3) == 0 { " " } else { "" };
        let mut out = String::new();
        if unary && rng.below(4) == 0 {
            out += "-";
            out += sp(rng);
        }
        for i in 0..rng.between(1, 4) {
            if i > 0 {
                out += sp(rng);
                out.push(ops[rng.below(ops.len() as u64) as usize] as char);
                out += sp(rng);
            }
            if depth > 0 && rng.below(3) == 0 {
                out += "(";
                out += sp(rng);
                out += &gen_expr(rng, ops, depth - 1, unary, spaces);
                out += sp(rng);
                out += ")";
            } else {
                out += &rng.below(30).to_string();
            }
        }
        out
    }

    fn to_words(s: &str) -> String {
        s.replace('+', "add")
            .replace('-', "sub")
            .replace('*', "mul")
            .replace('/', "div")
    }

    #[test]
    fn calculators_match_grammar() {
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        for _ in 0..2000 {
            let e = gen_expr(&mut rng, b"+-", 3, true, true);
            let want = Grammar::eval(&e).unwrap();
            for (name, f) in CALC1 {
                assert_eq!(f(e.clone()) as i64, want, "{name} {e:?}");
            }

            let e = gen_expr(&mut rng, b"+-*/", 0, false, true);
            if let Some(want) = Grammar::eval(&e) {
                for (name, f) in CALC2 {
                    assert_eq!(f(e.clone()) as i64, want, "{name} {e:?}");
                }
                assert_eq!(
                    Solution::calculate2_variant(to_words(&e)) as i64,
                    want,
                    "{e:?}"
                );
            }

            let e = gen_expr(&mut rng, b"+-*/", 3, false, false);
            if let Some(want) = Grammar::eval(&e) {
                assert_eq!(Solution::calculate3(e.clone()) as i64, want, "{e:?}");
            }
        }
    }

    #[test]
    fn calculators_large_inputs() {
        // 224 at length 3·10^5: the deepest nesting, a long chain, and
        // nesting that flips the sign at every level: f(d) = 1 - f(d-1),
        // f(0) = 1
        let deep = "(".repeat(149999) + "1" + &")".repeat(149999);
        let chain = "1+".repeat(149999) + "1";
        let flips = "1-(".repeat(74999) + "1" + &")".repeat(74999);
        for (name, f) in [CALC1[0], CALC1[2]] {
            assert_eq!(f(deep.clone()), 1, "{name}");
            assert_eq!(f(chain.clone()), 150000, "{name}");
            assert_eq!(f(flips.clone()), 0, "{name}");
        }
        // the recursive version only to 2000 levels: it takes a call per '('
        let calc = Solution::calculate_recursive;
        assert_eq!(calc("(".repeat(2000) + "1" + &")".repeat(2000)), 1);
        assert_eq!(calc("1-(".repeat(2000) + "1" + &")".repeat(2000)), 1);
        assert_eq!(calc(chain), 150000);

        // 227 at length 3·10^5
        for (name, f) in CALC2 {
            assert_eq!(f("2*1+".repeat(74999) + "1"), 149999, "{name}");
            assert_eq!(f("7/2-3+".repeat(49999) + "0"), 0, "{name}");
        }
        assert_eq!(
            Solution::calculate2_variant("2mul1add".repeat(37499) + "1" + &"add1".repeat(75000)),
            149999
        );

        // 772 at length 10^4
        let calc3 = Solution::calculate3;
        assert_eq!(calc3("1+(".repeat(2499) + "1" + &")".repeat(2499)), 2500);
        assert_eq!(calc3("(".repeat(4999) + "1" + &")".repeat(4999)), 1);
        assert_eq!(calc3("2*(".repeat(1666) + "1" + &")/2".repeat(1666)), 1);
    }
}
