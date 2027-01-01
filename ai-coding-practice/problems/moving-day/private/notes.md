# Notes for the interviewer

Spoilers. The candidate reads this only after the debrief.

## The bugs

1. `load_boxes` cuts the decimals off before it changes the unit, so 55.5 kg becomes 55.0. Loads look lighter than they are, and a plan could be unsafe.
2. `is_safe` calls a van that is exactly full unsafe.

Good questions: which of the two is dangerous in real life? Why store weights as whole numbers?

## The feature

Bin packing: the fewest vans. The plain answer tries 0, 1, 2... vans and every van for every box. Putting each box in the first van with room is quick, but not always best: test_three_and_three catches it even when the boxes are sorted heaviest first.

Good questions: is there a number of vans you can't beat, whatever the order? When does heaviest-first fail?

## Scale

- **office_move:** 900 mostly small boxes. Trying every van for every box is hopeless, but heaviest-first needs 125 vans, and the total weight divided by the capacity, rounded up, is also 125. So the quick answer is proved best and no search is needed.
- **flat_move:** 27 large boxes, which fit into 9 vans only when every van is exactly full. Heaviest-first needs 10. Here a search is needed, and it has to be pruned: heaviest box first, skip vans with the same load, and count the wasted room, since none may be lost.

Strong: computes the lower limit, uses it to stop early, and prunes the search for a reason they can name. Solid: gets the office move right and explains why the flat move still fails.

Follow-ups if time is left: two boxes may not share a van; vans of two sizes; boxes arrive one at a time.
