# Notes for the interviewer

Spoilers. The candidate reads this only after the debrief.

## The bugs

1. `load_words` starts a new set for every line, so only the last line's words survive.
2. `word_ends` stops one position early, so a word that ends the message is never found.

Good questions: why do the other tests for `word_ends` pass? What does "one past the last letter" mean for the range?

## The feature

From each position, try every word that starts there and keep the shortest split of the rest. Taking the longest word first is the tempting mistake, and test_longest_first_is_not_always_right catches it.

Good questions: when do two different beginnings lead to the same remaining problem? What is the answer for an empty rest?

## Scale

- **humming:** only 301 letters, but every stretch can be split in many ways, and the message has no answer, so plain recursion tries them all. Remember the answer for each position.
- **night_shift:** 41040 letters. Remembering isn't enough: `word_ends` looks at every end up to the end of the message, and recursion runs out of depth. Stop at the length of the longest word, and fill a table from the back.

Strong: sees that the two messages fail for different reasons and fixes both. Solid: remembers positions, and can say what still stops the long message.

Follow-ups if time is left: each word has a frequency and the likeliest split wins; one letter may be wrong; messages arrive a piece at a time.
