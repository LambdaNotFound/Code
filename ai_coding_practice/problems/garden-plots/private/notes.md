# Notes for the interviewer

Spoilers. The candidate reads this only after the debrief.

## The bugs

1. `add_plot` keeps the list it is given. A plot read as "as a1" then shares one list with a1, and ruling out a crop for one rules it out for both.
2. `conflicts` reports each pair twice, once from each side.

Good questions: why does the first bug stay hidden until somebody changes their mind? What else could go wrong when two objects share a list?

## The feature

Backtracking: give a plot a crop, go on, and come back if a later plot has none left.

Good questions: why check only the plot you just filled, not the whole plan? What has to be undone when you come back?

## Scale

- **back_yards:** 41 gardens that don't touch each other, and the last one has no plan. Plain backtracking blames the gardens before it and tries all their plans again. Solve each separate garden on its own and stop at the first that fails.
- **park:** one garden of 220 plots, so splitting does nothing. File order makes bad choices early and notices them late. Plant the plot with the fewest crops left first, and take each crop away from the neighbours at once, so that a dead end shows immediately.

Strong: sees that the gardens are separate from the data, and picks the next plot by how few crops it has left. Solid: gets one of the two and explains the other.

Follow-ups if time is left: some gardeners have a favourite crop; at most ten plots may grow garlic; a new plot is added to a finished plan.
