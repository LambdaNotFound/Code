package design

import (
	"strconv"
	"strings"
)

/**
 * 271. Encode and Decode Strings
 *
 * Design an algorithm to encode a list of strings to a single string, and to
 * decode that string back to the original list. Strings may hold any of the
 * 256 ASCII characters, so no character is safe as a plain delimiter.
 *
 * Length prefix: each string becomes len + "#" + string. Decode reads digits
 * up to the first '#', then takes exactly len bytes, so a '#' or digits inside
 * a string are never mistaken for a prefix.
 *
 * Time: O(total length) for both
 * Space: O(total length)
 */
type Solution struct{}

func (s *Solution) Encode(strs []string) string {
	var sb strings.Builder
	for _, str := range strs {
		sb.WriteString(strconv.Itoa(len(str)))
		sb.WriteByte('#')
		sb.WriteString(str)
	}
	return sb.String()
}

func (s *Solution) Decode(encoded string) []string {
	list := make([]string, 0)

	for left, right := 0, 0; right < len(encoded); {
		if encoded[right] != '#' {
			right++
		} else {
			l, _ := strconv.Atoi(encoded[left:right])
			str := encoded[right+1 : right+1+l]
			list = append(list, str)

			left = right + 1 + l
			right = left
		}
	}

	return list
}
