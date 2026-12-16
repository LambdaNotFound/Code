package stack

import "fmt"

func ExampleIsValid() {
	for _, s := range []string{"()", "()[]{}", "(]", "([)]", "{[]}", "]"} {
		fmt.Print(IsValid(s), " ")
	}
	fmt.Println()
	// Output: true true false false true false
}

func ExampleEvalRPN() {
	fmt.Println(EvalRPN([]string{"2", "1", "+", "3", "*"}))
	fmt.Println(EvalRPN([]string{"4", "13", "5", "/", "+"}))
	fmt.Println(EvalRPN([]string{"10", "6", "9", "3", "+", "-11", "*", "/", "*", "17", "+", "5", "+"}))
	// Output:
	// 9
	// 6
	// 22
}

func ExampleCalculate() {
	for _, s := range []string{
		"1 + 1", " 2-1 + 2 ", "(1+(4+5+2)-3)+(6+8)", // 224
		"3+2*2", " 3/2 ", " 3+5 / 2 ", // 227
		"2*(5+5*2)/3+(6/2+8)", "6-4/2", // 772
		"-(2+3)", "1-(     -2)", // unary minus
	} {
		fmt.Print(Calculate(s), " ")
	}
	fmt.Println()
	// Output: 2 3 23 7 1 5 21 4 -5 3
}

func ExampleDecodeString() {
	fmt.Println(DecodeString("3[a]2[bc]"), DecodeString("3[a2[c]]"), DecodeString("2[abc]3[cd]ef"))
	// Output: aaabcbc accaccacc abcabccdcdcdef
}
