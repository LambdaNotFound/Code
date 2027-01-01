# Notes for the interviewer

Spoilers. The candidate reads this only after the debrief.

## The bugs

Both are in `board.py`:

1. `moves` uses the same range for one and for two pebbles, so it misses taking the last single pebble of a row.
2. `play` removes only one pebble when two are taken from a row.

Good questions: which boards still work with the first bug? How did you check that the two failures have different causes?

## The feature

A board is won if some move leads to a board that is lost for the other player. Written as recursion it is four lines.

Good questions: what is the answer for an empty board, and why? Which boards come up again and again?

## Scale

- **long_rows:** three rows, but they split into very many boards. Remembering boards helps, and sorting the rows first helps much more, because 3-1 and 1-3 are the same game.
- **many_rows:** 57 short rows. Even sorted, there are too many combinations. Two equal rows cancel out, since any move on one can be copied on the other, so pairs can be dropped before looking the board up.

Sorting, remembering and dropping pairs is enough to pass both. The reference goes one step further: rows don't affect each other, so each length gets one value, and values combine with xor (the Sprague-Grundy theorem). Don't expect it, and don't mark anyone down for not knowing it.

Strong: finds the sorted form and the cancelling pairs, and argues why both are safe. Solid: remembers boards, and can say why many rows stay slow.

One trap: after sorting or dropping rows, the move must still be given for the original board.

Follow-ups if time is left: whoever takes the last pebble loses; taking up to three; the computer plays at an easy level.
