package stack

import (
	"errors"
	"go/ast"
	"go/parser"
	"go/token"
	"math/rand"
	"strconv"
	"strings"
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_calculate(t *testing.T) {
	tests := []struct {
		name     string
		input    string
		expected int
	}{
		// Basic arithmetic
		{"addition", "1 + 1", 2},
		{"subtraction", "2 - 1", 1},
		{"chain_add_sub", "2 - 1 + 2", 3},
		{"single_number", "42", 42},
		{"spaces_only_number", "   3   ", 3},

		// Parentheses
		{"single_parens", "(1 + 1)", 2},
		{"nested_parens", "(1+(4+5+2)-3)+(6+8)", 23},
		{"deep_nesting", "((((1+2))))", 3},
		{"double_parens", "((2))", 2},

		// Unary minus
		{"unary_before_parens", "-(3 + 4)", -7},
		{"unary_before_number", "-3 + 1", -2},
		{"unary_nested", "-(1-(2+3))", 4}, // -(1-5) = -(-4) = 4
		{"unary_inside_parens", "1-(-2)", 3},

		// Edge cases
		{"zero", "0", 0},
		{"negative_result", "1 - 5", -4},
		{"negative_inside_parens", "1 - (5 - 2)", -2},
		{"chain_parens", "(1)-(2)-(3)", -4},
		{"multiple_spaces", " 2-   1 +   2 ", 3},
		{"complex_spaces", " ( 7 -( 3 + (2 - 1) ) ) ", 3},
		{"large_number", "100 - 99", 1},
		{"multi_digit", "12 + 34", 46},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, calculate(tt.input), "calculate")
			assert.Equal(t, tt.expected, calculateRecursive(tt.input), "calculateRecursive")
			assert.Equal(t, tt.expected, calculate3(tt.input), "calculate3")
		})
	}
}

func Test_calculate2(t *testing.T) {
	tests := []struct {
		name     string
		input    string
		expected int
	}{
		// LeetCode examples
		{"add_mul", "3+2*2", 7},
		{"div_only", "3/2", 1},
		{"add_div", "3+5/2", 5}, // 3 + 2 = 5 (5/2=2 integer division)

		// Operator precedence
		{"mul_before_add", "2+3*4", 14},
		{"div_before_sub", "10-6/3", 8},
		{"mul_and_div", "6*2/4", 3},
		{"all_four_ops", "14-3/2*4+5", 15}, // 14 - (3/2)*4 + 5 = 14 - 1*4 + 5 = 15

		// Single operations
		{"single_add", "1+2", 3},
		{"single_sub", "5-3", 2},
		{"single_mul", "4*3", 12},
		{"single_div", "10/3", 3},
		{"single_number", "42", 42},

		// Spaces
		{"spaces_around_ops", " 3 / 2 ", 1},
		{"leading_trailing_spaces", " 3+5 / 2 ", 5},

		// Chain same operation
		{"chain_add", "1+2+3+4", 10},
		{"chain_mul", "2*3*4", 24},
		{"chain_div", "100/10/2", 5},

		// Negative results
		{"negative_result", "1-5", -4},
		{"negative_intermediate", "3*2-10", -4},
		{"negative_divided", "1-7/2*3", -8}, // 1 - 3*3
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, calculate2(tt.input), "calculate2")
			assert.Equal(t, tt.expected, calculate3(tt.input), "calculate3")
		})
	}
}

func Test_calculate2Variant(t *testing.T) {
	tests := []struct {
		name     string
		input    string
		expected int
	}{
		// LeetCode examples
		{"add_mul", "3add2mul2", 7},
		{"div_only", "3div2", 1},
		{"add_div", "3add5div2", 5}, // 3 + 2 = 5 (5/2=2 integer division)

		// Operator precedence
		{"mul_before_add", "2add3mul4", 14},
		{"div_before_sub", "10sub6div3", 8},
		{"mul_and_div", "6mul2div4", 3},
		{"all_four_ops", "14sub3div2mul4add5", 15}, // 14 - (3/2)*4 + 5 = 14 - 1*4 + 5 = 15

		// Single operations
		{"single_add", "1add2", 3},
		{"single_sub", "5sub3", 2},
		{"single_mul", "4mul3", 12},
		{"single_div", "10div3", 3},
		{"single_number", "42", 42},

		// Spaces
		{"spaces_around_ops", " 3 div 2 ", 1},
		{"leading_trailing_spaces", " 3add5 div 2 ", 5},

		// Chain same operation
		{"chain_add", "1add2add3add4", 10},
		{"chain_mul", "2mul3mul4", 24},
		{"chain_div", "100div10div2", 5},

		// Negative results
		{"negative_result", "1sub5", -4},
		{"negative_intermediate", "3mul2sub10", -4},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, calculate2Variant(tt.input))
		})
	}
}

func Test_calculate3(t *testing.T) {
	tests := []struct {
		name     string
		input    string
		expected int
	}{
		// LeetCode 772 examples
		{"leetcode_1", "1+1", 2},
		{"leetcode_2", "6-4/2", 4}, // 6 - 2 = 4
		{"leetcode_3", "2*(5+5*2)/3+(6/2+8)", 21},
		{"leetcode_4", "(2+6*3+5-(3*14/7+2)*5)+3", -12},
		{"leetcode_5", "2*(3+4)-1", 13},

		// Operator precedence (* and / before + and -)
		{"mul_before_add", "2+3*4", 14},
		{"div_before_sub", "10-6/3", 8},
		{"chain_mul_div", "6*2/4", 3},  // left-to-right: (6*2)/4 = 3
		{"chain_div_mul", "8/2*3", 12}, // left-to-right: (8/2)*3 = 12

		// Parentheses override precedence
		{"parens_add_first", "(1+2)*3", 9},
		{"parens_vs_mul", "(2+3)*(4+5)", 45},
		{"parens_in_div", "10/(2+3)", 2}, // 10/5 = 2
		{"deep_parens", "((1+2))", 3},
		{"nested_mul", "((3+2)*2)", 10},
		{"negative_group_divided", "(1-8)/2", -3}, // truncates toward zero

		// All four operators with parentheses
		{"mixed_all", "(1+2)*(3+(4*5))", 69}, // 3*(3+20) = 3*23 = 69
		{"sub_in_parens", "(10-3)*2", 14},
		{"div_in_parens", "(10/2)+3", 8},

		// Integer division truncates toward zero
		{"int_div", "7/2", 3},
		{"int_div_exact", "10/2", 5},
		{"int_div_chain", "100/10/2", 5},

		// Single operations and numbers
		{"single_number", "5", 5},
		{"single_add", "1+2", 3},
		{"single_mul", "4*3", 12},
		{"single_div", "10/3", 3},

		// Negative results
		{"negative_result", "1-5", -4},
		{"negative_mul", "10-3*4", -2}, // 10 - 12 = -2
		{"zero_result", "3-3", 0},

		// Multi-digit numbers
		{"multi_digit", "100*2+50/5", 210}, // 200 + 10 = 210
		{"large_parens", "(100+200)*3", 900},

		// Chain same operation
		{"chain_add", "1+2+3+4", 10},
		{"chain_mul", "1*2*3*4", 24},
		{"chain_sub", "10-1-2-3", 4},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.expected, calculate3(tt.input))
		})
	}
}

// ---- oracle: Go's own parser ----

var errSkip = errors.New("division by zero or a value outside 32 bits")

// evalGo evaluates s with go/parser, whose precedence and truncating
// division match all three problems'. It returns errSkip for inputs
// LeetCode rules out.
func evalGo(s string) (int, error) {
	e, err := parser.ParseExpr(strings.ReplaceAll(s, " ", ""))
	if err != nil {
		return 0, err
	}
	var eval func(e ast.Expr) (int, error)
	eval = func(e ast.Expr) (int, error) {
		var v int
		switch e := e.(type) {
		case *ast.BasicLit:
			return strconv.Atoi(e.Value)
		case *ast.ParenExpr:
			return eval(e.X)
		case *ast.UnaryExpr: // only '-'
			x, err := eval(e.X)
			return -x, err
		case *ast.BinaryExpr:
			x, err := eval(e.X)
			if err != nil {
				return 0, err
			}
			y, err := eval(e.Y)
			if err != nil {
				return 0, err
			}
			switch e.Op {
			case token.ADD:
				v = x + y
			case token.SUB:
				v = x - y
			case token.MUL:
				v = x * y
			case token.QUO:
				if y == 0 {
					return 0, errSkip
				}
				v = x / y
			}
		}
		if v < -1<<31 || v >= 1<<31 {
			return 0, errSkip
		}
		return v, nil
	}
	return eval(e)
}

// exprGen writes random valid expressions: terms joined by ops, a term
// being a number or, while depth lasts, a parenthesized expression. With
// unary set, an expression may open with '-', as 224 allows.
type exprGen struct {
	r      *rand.Rand
	ops    string
	depth  int
	unary  bool
	spaces bool
}

func (g exprGen) space() string {
	if g.spaces && g.r.Intn(3) == 0 {
		return " "
	}
	return ""
}

func (g exprGen) expr(depth int) string {
	var sb strings.Builder
	if g.unary && g.r.Intn(4) == 0 {
		sb.WriteString("-" + g.space())
	}
	for i := 0; i < 1+g.r.Intn(4); i++ {
		if i > 0 {
			sb.WriteString(g.space() + string(g.ops[g.r.Intn(len(g.ops))]) + g.space())
		}
		if depth > 0 && g.r.Intn(3) == 0 {
			sb.WriteString("(" + g.space() + g.expr(depth-1) + g.space() + ")")
		} else {
			sb.WriteString(strconv.Itoa(g.r.Intn(30)))
		}
	}
	return sb.String()
}

func Test_calculators_matchGoParser(t *testing.T) {
	r := rand.New(rand.NewSource(1))
	gen224 := exprGen{r: r, ops: "+-", depth: 3, unary: true, spaces: true}
	gen227 := exprGen{r: r, ops: "+-*/", spaces: true}
	gen772 := exprGen{r: r, ops: "+-*/", depth: 3}
	words := strings.NewReplacer("+", "add", "-", "sub", "*", "mul", "/", "div")
	for it := 0; it < 2000; it++ {
		e := gen224.expr(gen224.depth)
		want, err := evalGo(e)
		if !assert.NoError(t, err, "224 %q", e) {
			continue
		}
		assert.Equal(t, want, calculate(e), "224 calculate %q", e)
		assert.Equal(t, want, calculateRecursive(e), "224 calculateRecursive %q", e)
		assert.Equal(t, want, calculate3(e), "224 calculate3 %q", e)

		e = gen227.expr(0)
		if want, err := evalGo(e); err == nil {
			assert.Equal(t, want, calculate2(e), "227 %q", e)
			assert.Equal(t, want, calculate3(e), "227 calculate3 %q", e)
			assert.Equal(t, want, calculate2Variant(words.Replace(e)), "227 variant %q", e)
		} else {
			assert.ErrorIs(t, err, errSkip, "227 %q", e)
		}

		e = gen772.expr(gen772.depth)
		if want, err := evalGo(e); err == nil {
			assert.Equal(t, want, calculate3(e), "772 %q", e)
		} else {
			assert.ErrorIs(t, err, errSkip, "772 %q", e)
		}
	}
}

func Test_calculators_largeInputs(t *testing.T) {
	// 224 at length 3·10^5: the deepest nesting, a long chain, and nesting
	// that flips the sign at every level: f(d) = 1 - f(d-1), f(0) = 1
	deep := strings.Repeat("(", 149999) + "1" + strings.Repeat(")", 149999)
	chain := strings.Repeat("1+", 149999) + "1"
	flips := strings.Repeat("1-(", 74999) + "1" + strings.Repeat(")", 74999)
	for _, f := range []struct {
		name string
		f    func(string) int
	}{{"calculate", calculate}, {"calculateRecursive", calculateRecursive}, {"calculate3", calculate3}} {
		assert.Equal(t, 1, f.f(deep), "224 deep %s", f.name)
		assert.Equal(t, 150000, f.f(chain), "224 chain %s", f.name)
		assert.Equal(t, 0, f.f(flips), "224 flips %s", f.name)
	}

	// 227 at length 3·10^5
	assert.Equal(t, 149999, calculate2(strings.Repeat("2*1+", 74999)+"1"))
	assert.Equal(t, 0, calculate2(strings.Repeat("7/2-3+", 49999)+"0"))
	assert.Equal(t, 149999, calculate2Variant(strings.Repeat("2mul1add", 37499)+"1"+strings.Repeat("add1", 75000)))

	// 772 at length 10^4
	assert.Equal(t, 2500, calculate3(strings.Repeat("1+(", 2499)+"1"+strings.Repeat(")", 2499)))
	assert.Equal(t, 1, calculate3(strings.Repeat("(", 4999)+"1"+strings.Repeat(")", 4999)))
	assert.Equal(t, 1, calculate3(strings.Repeat("2*(", 1666)+"1"+strings.Repeat(")/2", 1666)))
}
