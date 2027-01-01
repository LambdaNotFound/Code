# Notes for the interviewer

Spoilers. The candidate reads this only after the debrief.

## The bugs

1. `load_lines` skips the first line, as if the file had a heading. The first bird can never be suggested.
2. In `distance`, adding a letter looks at the row above instead of the current row, so a missing letter is miscounted. Extra and replaced letters still work.

Good questions: what does each cell of the table mean? Why did the tests for extra and replaced letters pass?

## The feature

Edit distance against every name, keeping the smallest, with ties broken by the alphabet. A strong candidate passes the tie rule to `min` as part of the key.

Good questions: what does one comparison cost, and how many are there? Why is a name of very different length never the answer?

## Scale

1848 names. Comparing every entry with every name is far too slow on both logs, for different reasons:

- **ferry_log:** 12,000 entries, but only 4 different misspellings, and about half the entries are already correct. Look up correct names in a set and remember each answer.
- **marsh_log:** 90 entries, all different and all wrong. Here each search has to get cheaper: start with names of similar length, skip names whose letters can't match well enough, and stop a comparison once it is worse than the best so far.

Remembering answers does nothing for the marsh log. Cheaper comparisons alone may not save the ferry log.

Strong: reads both logs, names the two reasons, and fixes the cheap one first. Solid: fixes one and describes the other.

Follow-ups if time is left: swapped neighbouring letters count as one change; suggest three names instead of one; the checklist grows to a million names.
