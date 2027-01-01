# Notes for the interviewer

Spoilers. The candidate reads this only after the debrief.

## The bugs

1. `is_open` compares the column with the number of rows. Square maps work; on a wide map the right side can't be reached.
2. `is_safe` adds a tank at each well instead of filling it, so two wells in a row give more water than the tank holds.

Good questions: why does no test with a square map catch the first one? What would a driver see if the second one shipped?

## The feature

Breadth-first search, where the state is the cell and the water left. Marking only cells as visited is the classic mistake: a detour to a well passes the same cells again with more water.

Good questions: what does "visited" mean here? When is it worth coming back to a cell?

## Scale

- **salt_flats:** a tank of 5,000 litres, so each cell can be reached with hundreds of different amounts of water. Ignoring water when the tank is larger than the map fixes this map only.
- **dunes:** a tank of 70 litres and hundreds of wells, with a dry strip too wide to cross. There is no route, so the search can't stop early and has to go through everything it can reach.

One idea fixes both: steps only grow during the search, so a later visit to a cell is useless unless it brings more water than any earlier visit. Keep the most water seen per cell.

Strong: states that rule and says why it is safe. Solid: finds a shortcut for the salt flats and can say why the dunes stay slow.

Follow-ups if time is left: return the route itself; some cells use two litres; wells run dry after one visit.
