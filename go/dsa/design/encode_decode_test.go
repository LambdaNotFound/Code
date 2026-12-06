package design

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_EncodeDecodeStrings(t *testing.T) {
	testCases := []struct {
		name  string
		input []string
	}{
		{"basic", []string{"neet", "code", "love", "you"}},
		{"leetcode_example", []string{"Hello", "World"}},
		{"empty_strings", []string{"", ""}},
		{"single_word", []string{"hello"}},
		{"string_with_delimiter", []string{"a#b", "c#d"}}, // '#' inside string
		{"string_with_numbers_in_prefix", []string{"10hello", "world"}},
		{"empty_list", []string{}},
		{"single_empty_string", []string{""}},
		{"spaces_and_special", []string{"hello world", "foo#bar", "3#abc"}},
		{"length_with_two_digits", []string{"abcdefghijklmnop", "x"}},
		{"all_ascii", []string{"\x00\x01#\xff", "#", "##", "0#"}},
	}

	sol := &Solution{}
	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.input, sol.Decode(sol.Encode(tc.input)))
		})
	}
}

func Test_Encode_format(t *testing.T) {
	sol := &Solution{}
	assert.Equal(t, "5#Hello5#World", sol.Encode([]string{"Hello", "World"}))
	assert.Equal(t, "0#3#a#b", sol.Encode([]string{"", "a#b"}))
	assert.Equal(t, "", sol.Encode([]string{}))
}
