# Notes for the interviewer

Spoilers. The candidate reads this only after the debrief.

## The bugs

1. `cable` doesn't put the houses in a fixed order, so a cut reported as "h2 - h1" doesn't match the cable "h1 - h2".
2. `powered` replaces the waiting list instead of adding to it, so only one branch is followed from each house.

Good questions: why do a line and an island still pass? What would the control room see?

## The feature

After each report, remove the cable and search from the station again.

Good questions: what does one report cost? What changes between two reports?

## Scale

- **coast:** 13000 cables and 7900 reports, and 900 of the reports repeat an earlier cut. Searching again after every report is too slow.
- **valley:** one long line of 24000 houses. The same slowness, and it also breaks anything recursive.

Groups are hard to split but easy to join, so run the storm backwards: start with every cut cable gone, and put the cables back from the last report to the first, with union-find and the size of the station's group. A cable reported twice must come back only at its first report. That trap is the reason for the repeats.

Strong: turns the storm around and deals with repeats before a test fails. Solid: explains that only joining is cheap, or skips the search when a cut cable had no power, and can say why that isn't enough.

Follow-ups if time is left: cables are repaired during the storm; two stations; name the houses that lose power at each report.
