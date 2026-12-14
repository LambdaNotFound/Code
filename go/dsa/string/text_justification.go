package string

import "strings"

/**
 * 68. Text Justification
 *
 * Lay the words out in lines of exactly maxWidth characters. A line takes
 * as many words as fit with one space between them, and its spare spaces
 * are spread over its gaps as evenly as possible, extra ones going to the
 * leftmost gaps. A line with one word, and the last line, are
 * left-justified and padded with spaces on the right.
 *
 * How do you greedily pack words onto each line?
 * Given totalSpaces and gaps, how do you compute spacesPerGap and extraSpaces?
 * How do you handle the single word edge case on a line — no gaps to distribute spaces into?
 * How do you differentiate the last line from regular lines?
 *
 * Greedy: a word joins the line while its letters, one space per word
 * already there, and the new word fit. When it doesn't, the line is
 * justified: each gap gets spare / gaps spaces, and the first spare % gaps
 * gaps one more. The words left over after the loop are the last line.
 *
 * Time: O(L), L the total length of the output
 * Space: O(L)
 */
func fullJustify(words []string, maxWidth int) []string {
	res := []string{}
	lineWords := []string{}
	lineLetters := 0

	justify := func(lineWords []string, lineLetters int) string {
		if len(lineWords) == 1 { // handle single word in a line
			return lineWords[0] + strings.Repeat(" ", maxWidth-lineLetters)
		}

		gaps := len(lineWords) - 1
		spacePerGap := (maxWidth - lineLetters) / gaps
		spaceExtra := (maxWidth - lineLetters) % gaps

		var sb strings.Builder
		for i, word := range lineWords {
			sb.WriteString(word)
			if i < gaps {
				spaces := spacePerGap
				if i < spaceExtra {
					spaces++
				}
				sb.WriteString(strings.Repeat(" ", spaces))
			}
		}
		return sb.String()
	}

	for _, word := range words {
		if lineLetters+len(word)+len(lineWords) > maxWidth {
			line := justify(lineWords, lineLetters)
			res = append(res, line)

			lineWords = []string{}
			lineLetters = 0
		}

		lineWords = append(lineWords, word)
		lineLetters = lineLetters + len(word)
	}

	lastLine := strings.Join(lineWords, " ") // justify last line
	lastLine = lastLine + strings.Repeat(" ", maxWidth-len(lastLine))
	res = append(res, lastLine)

	return res
}
