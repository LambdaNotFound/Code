# Notes for the interviewer

Spoilers. The candidate reads this only after the debrief.

## The bugs

1. `load_acts` splits members on "," and keeps the spaces and the newline, so " Bo" and "Bo" are two people. `test_reads_member_names` shows it. Every later answer depends on it: with the bug, a clash goes unseen.
2. `is_playable` replaces `busy` instead of adding to it, so it compares each act only with the one before. `test_same_musician_opens_and_closes` shows it.

Good questions: why did the other playable tests pass with the second bug in place? What would the first bug have done to best_lineup, and would a test have caught it?

## The feature

Choosing acts that share no member, for the most fans: weighted set packing. The plain answer is take-or-skip recursion, carrying the musicians already booked. Picking the biggest act first is wrong: on the small sheet it gives 870, and the best is 1060 (Night Ferry, Paper Tigers, Slow Comet, Glass Harbour).

Good questions: when does biggest-first go wrong? What does the recursion need to remember? How many line-ups can there be?

## Scale

Take-or-skip doesn't finish on either sheet, even with a "fans still available" cut-off. The sheets are hard in different ways:

- **village_sheet:** 320 acts, only 16 musicians. Many acts compete for few people. What matters is who is still free, which has at most 2^16 states, however many acts there are. Settle one musician at a time: nobody books them, or one of their acts does. Remember the best answer per set of free musicians.
- **city_sheet:** 110 acts, 128 musicians. Too many for a table over everyone. But they fall into ten scenes that share nobody, so each can be solved alone and the answers added up.

The reference does both: split into groups, then the table in each group. It takes about 0.05 s on the village sheet and less on the city sheet.

Strong: reads the sheets, counts acts and musicians, and says why the same code is slow for two reasons. Solid: solves one sheet and can describe the other. A candidate who explains both and codes one has done well.

Follow-ups if time is left: each musician may play twice; the festival has only eight slots; which single act, if it dropped out, would cost the most?
