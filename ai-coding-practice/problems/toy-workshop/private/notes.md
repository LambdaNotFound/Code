# Notes for the interviewer

Spoilers. The candidate reads this only after the debrief.

## The bugs

1. `load_catalogue` overwrites the number when a part is listed twice in one line, so the order comes up short.
2. `contains` looks only two levels deep.

Good questions: why does the test for a part of a part pass? How would the workshop notice the first bug?

## The feature

Take the toy apart recursively, multiply the numbers on the way down, and add up what is bought.

Good questions: what happens when two parts contain the same third part? Where does the count get multiplied?

## Scale

- **robot:** only 181 things to build, but 45 layers, and each layer uses the one below several times. Plain recursion takes the same unit apart again and again. Remembering the list for one of each unit fixes it.
- **train:** 20000 cars, each inside the one before. Nothing is shared, but recursion runs out of depth, and carrying a full list up from every car copies it 20000 times.

One method handles both: visit each thing once, after everything that uses it, and push its number down to its parts. `bolt` parts make the copying cost visible.

Strong: names both shapes, and finds the order that lets each thing be handled once. Solid: remembers results for the robot, and can say why the train still fails.

Follow-ups if time is left: some parts are already in stock; a part has a price that changes; report a catalogue in which something contains itself.
