"""
LeetCode 68: Text Justification

translated from go/dsa/string/text_justification.go
"""


class Solution:
    """
    68. Text Justification

    Lay the words out in lines of exactly maxWidth characters. A line takes
    as many words as fit with one space between them, and its spare spaces
    are spread over its gaps as evenly as possible, extra ones going to the
    leftmost gaps. A line with one word, and the last line, are
    left-justified and padded with spaces on the right.

    How do you greedily pack words onto each line?
    Given totalSpaces and gaps, how do you compute spacesPerGap and extraSpaces?
    How do you handle the single word edge case on a line — no gaps to distribute spaces into?
    How do you differentiate the last line from regular lines?

    Greedy: a word joins the line while its letters, one space per word
    already there, and the new word fit. When it doesn't, the line is
    justified: each gap gets spare // gaps spaces, and the first
    spare % gaps gaps one more. The words left over after the loop are the
    last line.

    Time: O(L), L the total length of the output
    Space: O(L)
    translated from go/dsa/string/text_justification.go
    """

    def fullJustify(self, words: list[str], maxWidth: int) -> list[str]:
        def justify(line_words: list[str], line_letters: int) -> str:
            if len(line_words) == 1:  # handle single word in a line
                return line_words[0] + " " * (maxWidth - line_letters)

            gaps = len(line_words) - 1
            space_per_gap, space_extra = divmod(maxWidth - line_letters, gaps)
            parts = []
            for i, word in enumerate(line_words):
                parts.append(word)
                if i < gaps:
                    parts.append(" " * (space_per_gap + (1 if i < space_extra else 0)))
            return "".join(parts)

        res: list[str] = []
        line_words: list[str] = []
        line_letters = 0
        for word in words:
            if line_letters + len(word) + len(line_words) > maxWidth:
                res.append(justify(line_words, line_letters))
                line_words, line_letters = [], 0
            line_words.append(word)
            line_letters += len(word)

        last_line = " ".join(line_words)  # justify last line
        res.append(last_line + " " * (maxWidth - len(last_line)))
        return res
