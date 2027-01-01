# DSA mind map

All 274 LeetCode problems in [README.md](README.md), by family, then tag, then the technique the solution uses, plus the problems in [Hello Interview's code course](https://www.hellointerview.com/learn/code) that aren't solved here yet. The first map is the overview; each family below has its own, and [the last section](#hello-interviews-hierarchy) lists the course in its own order.

- **Branches** are the tag folders of [go/dsa/](go/dsa/). Four of them, `array`, `binary_tree`, `design` and `dp`, are split into several branches. The templates linked under each map write the patterns out in Go, Python and Rust.
- **Boxes** name what this repo's Go solution does, which isn't always what the folder name suggests: 1216 is in `string/` but is an interval DP.
- **⇄** marks a problem that is in more than one box, because the repo solves it more than one way.
- **○** marks a problem not solved here yet. Its box is the technique to solve it with.
- Names are shortened to fit. For the full name and links to the code, search README.md for the number.
- To add a problem, put its number and a short name on a new line in the box of its technique, and raise its tag's count in the overview. If it is already there with a ○, just delete the ○. `python3 scripts/check_mind_map.py` checks all this, and CI runs it.
- The Daily Practice page draws this file as a tree and links each box's own solution. If a problem has two README rows from one folder, name each box after its row's section, as Dijkstra and Bellman-Ford are for 787, or keep the boxes in the order of the rows.

## Overview

The numbers count problems per tag, including those marked ○.

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root((DSA))
    Arrays and prefix sums
      ["`Array · 14
Matrix · 4
Counting · 1
Prefix sum · 7`"]
    Strings and hashing
      ["`String · 14
Hash table · 8`"]
    Pointers and windows
      ["`Two pointers · 13
Sliding window · 13
Monotonic queue · 2`"]
    Stacks and linked lists
      ["`Stack · 13
Monotonic stack · 4
Linked list · 15`"]
    Search, sort and heaps
      ["`Binary search · 18
Divide and conquer · 3
Heap · 11
Ordered set · 1`"]
    Trees and tries
      ["`Binary tree · 26
Binary search tree · 6
Trie · 3`"]
    Graphs
      ["`BFS · 10
DFS · 7
Graph · 1
Topological sort · 5
Shortest path · 9
Union find · 5`"]
    Backtracking and greedy
      ["`Backtracking · 17
Greedy · 7`"]
    Dynamic programming
      ["`DP · 33
Memoization · 1
Bitmask DP`"]
    Design, math and bits
      ["`Design · 20
Simulation · 2
Math · 5
Bit manipulation · 5`"]
```

## Arrays and prefix sums

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root(("`Arrays and
prefix sums`"))
    Intervals
      ["`**Merge intervals**
56 Merge Intervals
57 Insert Interval
252 Meeting Rooms
435 Non-overlapping Intervals
759 Employee Free Time`"]
      ["`**Intersect two lists**
986 Interval List Intersections
1229 Meeting Scheduler`"]
      ["`**Sweep line**
253 Meeting Rooms II
1094 Car Pooling`"]
    Array
      ["`**Runs and gaps**
163 Missing Ranges
228 Summary Ranges`"]
      ["`**Value v goes to index v-1**
41 First Missing Positive`"]
      ["`**Rotate by reversing**
189 Rotate Array`"]
      ["`**Read and write pointers**
80 Remove Duplicates II`"]
    Matrix
      ["`**Walk the four bounds**
54 Spiral Matrix`"]
      ["`**Transpose, then reverse**
48 Rotate Image`"]
      ["`**Row and column flags**
73 Set Matrix Zeroes`"]
      ["`**Skip the zeros**
311 Sparse Matrix Multiplication`"]
    Counting
      ["`**Majority vote**
169 Majority Element`"]
    Prefix sum
      ["`**Subtract two prefixes**
Vowels in Substrings, not on LeetCode ○`"]
      ["`**Count matching prefixes**
437 Path Sum III
560 Subarray Sum Equals K
930 Binary Subarrays With Sum`"]
      ["`**First time a prefix is seen**
523 Continuous Subarray Sum
525 Contiguous Array`"]
      ["`**Prefix times suffix**
238 Product Except Self`"]
      ["`**Prefix plus binary search**
528 Random Pick with Weight`"]
```

Templates: [Array](notes/dsa_templates/array/) · [Matrix](notes/dsa_templates/matrix/) · [Counting](notes/dsa_templates/counting/) · [Prefix sum](notes/dsa_templates/prefix_sum/)

## Strings and hashing

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root(("`Strings and
hashing`"))
    String
      ["`**Palindrome from both ends**
125 Valid Palindrome
680 Valid Palindrome II`"]
      ["`**Interval DP**
1216 Valid Palindrome III`"]
      ["`**Digit by digit with a carry**
67 Add Binary
415 Add Strings`"]
      ["`**Parse characters**
8 String to Integer (atoi)
13 Roman to Integer`"]
      ["`**Keys, counts and order**
49 Group Anagrams
179 Largest Number
409 Longest Palindrome`"]
      ["`**Scan and build**
14 Longest Common Prefix
68 Text Justification
443 String Compression`"]
      ["`**Stack of survivors**
1047 Remove Adjacent Duplicates`"]
    Hash table
      ["`**Seen before?**
1 Two Sum
217 Contains Duplicate`"]
      ["`**Look up the reverse**
336 Palindrome Pairs`"]
      ["`**Start of a run**
128 Longest Consecutive Sequence ⇄`"]
      ["`**Count a fixed alphabet**
36 Valid Sudoku
242 Valid Anagram
383 Ransom Note`"]
      ["`**Count by key**
1152 Website Visit Pattern`"]
```

Templates: [String](notes/dsa_templates/string/) · [Hash table](notes/dsa_templates/hash_table/)

## Pointers and windows

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root(("`Pointers and
windows`"))
    Sliding window
      ["`**Last index seen**
219 Contains Duplicate II`"]
      ["`**Shortest valid window**
209 Minimum Size Subarray Sum`"]
      ["`**Cover a multiset**
30 Concatenation of All Words
76 Minimum Window Substring`"]
      ["`**Longest valid window**
3 Longest Without Repeating
340 At Most K Distinct
395 At Least K Repeating
424 Repeating Character Replacement
1004 Max Consecutive Ones III`"]
      ["`**Fixed size**
438 Find All Anagrams
1423 Maximum Points from Cards ○
2461 Distinct Subarrays of Length K ○
2933 High-Access Employees
Maximum Sum of Size K, not on LeetCode ○`"]
    Two pointers
      ["`**Read and write pointers**
27 Remove Element
283 Move Zeroes`"]
      ["`**Gap between two anchors**
838 Push Dominoes`"]
      ["`**Three-way partition**
75 Sort Colors`"]
      ["`**Swap, reverse the suffix**
31 Next Permutation`"]
      ["`**Fix one, then pair**
15 3Sum
16 3Sum Closest
611 Valid Triangle Number ○`"]
      ["`**From both ends**
11 Container With Most Water
167 Two Sum II
977 Squares of a Sorted Array`"]
      ["`**One pointer per sequence**
408 Valid Word Abbreviation
1570 Dot Product of Sparse Vectors`"]
    Monotonic queue
      ["`**Window maximum**
239 Sliding Window Maximum`"]
      ["`**Window max and min**
1438 Absolute Diff at Most Limit ⇄`"]
```

Templates: [Two pointers](notes/dsa_templates/two_pointers/) · [Sliding window](notes/dsa_templates/sliding_window/) · [Monotonic queue](notes/dsa_templates/mono_queue/)

## Stacks and linked lists

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root(("`Stacks and
linked lists`"))
    Linked list
      ["`**Count or keep a gap**
19 Remove Nth From End
61 Rotate List`"]
      ["`**Middle, then reverse**
143 Reorder List
234 Palindrome Linked List`"]
      ["`**Reverse links**
24 Swap Nodes in Pairs
25 Reverse in k-Group
206 Reverse Linked List`"]
      ["`**Map plus linked list**
146 LRU Cache ⇄`"]
      ["`**Merge sort**
148 Sort List ⇄`"]
      ["`**Dummy head**
2 Add Two Numbers
21 Merge Two Sorted Lists
328 Odd Even Linked List`"]
      ["`**Weave in the copies**
138 Copy List with Random Pointer`"]
      ["`**Fast and slow**
141 Linked List Cycle
876 Middle of the List`"]
    Monotonic stack
      ["`**Drop a larger top**
316 Remove Duplicate Letters`"]
      ["`**Fill a basin**
42 Trapping Rain Water`"]
      ["`**Span between lower bars**
84 Largest Rectangle in Histogram`"]
      ["`**Next greater**
739 Daily Temperatures`"]
    Stack
      ["`**Recursion as the stack**
2625 Flatten Nested Array`"]
      ["`**Save the outer context**
394 Decode String`"]
      ["`**Cancel against the top**
735 Asteroid Collision
844 Backspace String Compare
1209 Adjacent Duplicates II`"]
      ["`**Evaluate an expression**
150 Reverse Polish Notation
224 Basic Calculator
227 Basic Calculator II
772 Basic Calculator III`"]
      ["`**Matching pairs**
20 Valid Parentheses
32 Longest Valid Parentheses
921 Minimum Add to Make Valid
1249 Minimum Remove to Make Valid`"]
```

Templates: [Stack](notes/dsa_templates/stack/) · [Monotonic stack](notes/dsa_templates/mono_stack/) · [Linked list](notes/dsa_templates/linked_list/)

## Search, sort and heaps

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root(("`Search, sort
and heaps`"))
    Heap
      ["`**Top k**
215 Kth Largest Element ⇄
347 Top K Frequent Elements
692 Top K Frequent Words
973 K Closest Points to Origin`"]
      ["`**k-way merge**
23 Merge k Sorted Lists
632 Smallest Range Over K Lists`"]
      ["`**Simulate over time**
621 Task Scheduler ⇄
1942 Smallest Unoccupied Chair`"]
      ["`**Skip stale entries**
3408 Design Task Manager`"]
      ["`**Two heaps for a median**
295 Median from Data Stream ⇄
480 Sliding Window Median`"]
    Binary search
      ["`**Partition two arrays**
4 Median of Two Sorted Arrays`"]
      ["`**Search the answer**
378 Kth Smallest in Sorted Matrix ○
410 Split Array Largest Sum ○
875 Koko Eating Bananas ○
1011 Ship Packages in D Days ○`"]
      ["`**Search the window's start**
658 Find K Closest Elements`"]
      ["`**Staircase walk**
240 Search a 2D Matrix II`"]
      ["`**Lower bound**
34 First and Last Position
74 Search a 2D Matrix
229 Majority Element II (sorted)
278 First Bad Version
475 Heaters
704 Binary Search
1235 Job Scheduling ⇄`"]
      ["`**Rotated array**
33 Search in Rotated Array
81 Search in Rotated Array II
153 Minimum in Rotated Array
154 Minimum in Rotated Array II`"]
    Ordered set
      ["`**Window max and min**
1438 Absolute Diff at Most Limit ⇄`"]
    Divide and conquer
      ["`**Merge sort**
148 Sort List ⇄`"]
      ["`**Quickselect**
215 Kth Largest Element ⇄`"]
      ["`**Middle becomes the root**
109 Sorted List to BST`"]
```

Templates: [Binary search](notes/dsa_templates/binary_search/) · [Divide and conquer](notes/dsa_templates/divide_and_conquer/) · [Heap](notes/dsa_templates/heap/) · [Ordered set](notes/dsa_templates/ordered_set/)

## Trees and tries

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root(("`Trees
and tries`"))
    Binary tree, with a loop
      ["`**Traverse with a stack**
94 Inorder Traversal
144 Preorder Traversal
145 Postorder Traversal`"]
      ["`**Level by level**
102 Level Order Traversal
103 Zigzag Level Order
199 Right Side View
662 Maximum Width
863 Nodes at Distance K
958 Check Completeness
Level Order Sum, not on LeetCode ○`"]
    Trie
      ["`**Trie of all substrings**
3076 Shortest Uncommon Substring`"]
      ["`**Prefix tree**
208 Implement Trie
Prefix Matching, not on LeetCode ○`"]
      ["`**Wildcard branches**
211 Add and Search Words`"]
    Binary tree, recursive
      ["`**Return a value upward**
104 Maximum Depth
110 Balanced Binary Tree
124 Maximum Path Sum
543 Diameter
563 Binary Tree Tilt ○
687 Longest Univalue Path ○
1145 Coloring Game`"]
      ["`**Rebuild or rewire**
105 Build from Pre and Inorder
226 Invert Binary Tree`"]
      ["`**Compare two trees**
100 Same Tree
101 Symmetric Tree
572 Subtree of Another Tree`"]
      ["`**Pass state downward**
112 Path Sum ○
113 Path Sum II
987 Vertical Order
1026 Max Ancestor Difference`"]
      ["`**First node that sees both**
236 Lowest Common Ancestor`"]
    Binary search tree
      ["`**Delete by splicing**
450 Delete Node`"]
      ["`**Middle is the root**
108 Sorted Array to BST`"]
      ["`**In-order is sorted**
230 Kth Smallest`"]
      ["`**Carry low and high**
98 Validate BST`"]
      ["`**Go left or right**
235 Lowest Common Ancestor (BST)
285 Inorder Successor`"]
```

Templates: [Binary tree](notes/dsa_templates/binary_tree/) · [Binary search tree](notes/dsa_templates/bst/) · [Trie](notes/dsa_templates/trie/)

## Graphs

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root((Graphs))
    Shortest path
      ["`**Every pair of nodes**
1334 City With Fewest Neighbors ○`"]
      ["`**Dijkstra**
499 The Maze III
505 The Maze II
743 Network Delay Time
787 Cheapest Flights ⇄
1514 Maximum Probability`"]
      ["`**Smallest worst step**
407 Trapping Rain Water II
778 Swim in Rising Water
1631 Minimum Effort`"]
      ["`**Bellman-Ford, k+1 rounds**
787 Cheapest Flights ⇄`"]
    BFS
      ["`**Many sources at once**
417 Pacific Atlantic Water Flow
542 01 Matrix
994 Rotting Oranges`"]
      ["`**Components**
721 Accounts Merge`"]
      ["`**States as nodes**
127 Word Ladder ⇄
365 Water and Jug Problem
815 Bus Routes`"]
      ["`**From both ends**
127 Word Ladder ⇄
1197 Minimum Knight Moves`"]
      ["`**Grid, level by level**
1293 Grid with Obstacles
1730 Shortest Path to Get Food`"]
    Topological sort
      ["`**Build the graph first**
269 Alien Dictionary`"]
      ["`**Trim the leaves**
310 Minimum Height Trees`"]
      ["`**Kahn's algorithm**
207 Course Schedule
210 Course Schedule II
329 Longest Increasing Path`"]
    Graph
      ["`**Map original to copy**
133 Clone Graph`"]
    DFS
      ["`**Fill a region**
130 Surrounded Regions ○
200 Number of Islands
733 Flood Fill`"]
      ["`**Nested lists**
339 Nested List Weight Sum (BFS)
341 Flatten Nested List Iterator`"]
      ["`**Measure a region**
463 Island Perimeter
827 Making A Large Island`"]
    Union find
      ["`**Count components**
323 Connected Components
839 Similar String Groups`"]
      ["`**Smallest letter is the root**
1061 Smallest Equivalent String`"]
      ["`**Track sizes at the root**
128 Longest Consecutive Sequence ⇄`"]
      ["`**Is it a tree?**
261 Graph Valid Tree`"]
```

Templates: [BFS](notes/dsa_templates/bfs/) · [DFS](notes/dsa_templates/dfs/) · [Graph](notes/dsa_templates/graph/) · [Topological sort](notes/dsa_templates/topological_sort/) · [Shortest path](notes/dsa_templates/shortest_path/) · [Union find](notes/dsa_templates/union_find/)

407 is kept in `go/interview/`, not in a tag folder. It is here because it uses the same idea as 778 and 1631.

## Backtracking and greedy

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root(("`Backtracking
and greedy`"))
    Greedy
      ["`**Running balance**
134 Gas Station`"]
      ["`**Farthest reach**
45 Jump Game II ⇄
55 Jump Game ⇄
763 Partition Labels ○
1024 Video Stitching`"]
      ["`**Undo with a heap**
630 Course Schedule III`"]
      ["`**Count the idle slots**
621 Task Scheduler ⇄`"]
    Backtracking
      ["`**Reach a target sum**
39 Combination Sum ⇄`"]
      ["`**Subsets and combinations**
22 Generate Parentheses
77 Combinations
78 Subsets
90 Subsets II`"]
      ["`**Cut and prune**
131 Palindrome Partitioning ○
1593 Max Unique Substrings
2048 Numerically Balanced Number`"]
      ["`**Permutations**
46 Permutations
47 Permutations II`"]
      ["`**Place under constraints**
37 Sudoku Solver
51 N-Queens
465 Optimal Account Balancing`"]
      ["`**Paths in a grid**
79 Word Search
212 Word Search II`"]
      ["`**One choice per position**
17 Phone Number Letters
1087 Brace Expansion`"]
```

Templates: [Backtracking](notes/dsa_templates/backtracking/) · [Greedy](notes/dsa_templates/greedy/)

## Dynamic programming

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root(("`Dynamic
programming`"))
    One dimension
      ["`**Jumps**
45 Jump Game II ⇄
55 Jump Game ⇄
403 Frog Jump`"]
      ["`**Best ending here**
53 Maximum Subarray
152 Maximum Product Subarray`"]
      ["`**Take or skip**
198 House Robber
213 House Robber II
1235 Job Scheduling ⇄`"]
      ["`**Longest chain**
300 Longest Increasing Subsequence
1048 Longest String Chain`"]
      ["`**Prefix of a string**
91 Decode Ways
139 Word Break
140 Word Break II`"]
    Knapsack
      ["`**Each item once**
416 Partition Equal Subset Sum
494 Target Sum`"]
      ["`**Items reused**
39 Combination Sum ⇄
279 Perfect Squares
322 Coin Change
377 Combination Sum IV
518 Coin Change II`"]
    Bitmask DP
      ["`**State is a set of cities**
TSP, not on LeetCode`"]
    Memoization
      ["`**Recursion plus a cache**
70 Climbing Stairs`"]
    Two dimensions
      ["`**Grid**
62 Unique Paths
64 Minimum Path Sum
221 Maximal Square`"]
      ["`**Substring i to j**
5 Longest Palindromic Substring
647 Palindromic Substrings`"]
      ["`**Two sequences**
44 Wildcard Matching
718 Longest Repeated Subarray
727 Minimum Window Subsequence ○
1143 Longest Common Subsequence`"]
    State per step
      ["`**Few named states**
121 Best Time to Buy and Sell Stock
256 Paint House ○
265 Paint House II ○`"]
      ["`**Rounds over edges**
787 Cheapest Flights ⇄`"]
```

Templates: [DP](notes/dsa_templates/dp/) · [Memoization](notes/dsa_templates/memoization/) · [Bitmask DP](notes/dsa_templates/bitmask/)

## Design, math and bits

```mermaid
---
config:
  mindmap:
    maxNodeWidth: 340
---
mindmap
  root(("`Design, math
and bits`"))
    Bit manipulation
      ["`**XOR plus carry**
371 Sum of Two Integers`"]
      ["`**Reuse smaller counts**
338 Counting Bits`"]
      ["`**Shift bit by bit**
190 Reverse Bits
191 Number of 1 Bits`"]
      ["`**XOR cancels pairs**
268 Missing Number`"]
    Math
      ["`**Square and halve**
50 Pow(x, n)`"]
      ["`**Closed form**
1884 Egg Drop With 2 Eggs`"]
      ["`**Compare squared distance**
1828 Points Inside a Circle`"]
      ["`**Digit by digit**
7 Reverse Integer
9 Palindrome Number`"]
    Simulation
      ["`**Keep the leftover buffer**
157 Read N Characters
158 Read N Characters II`"]
    Design around a map
      ["`**Map plus array**
380 GetRandom O(1)
381 GetRandom O(1), duplicates`"]
      ["`**Buckets from scratch**
705 Design HashSet
706 Design HashMap`"]
      ["`**Map plus linked list**
146 LRU Cache ⇄
716 Max Stack
1429 First Unique Number`"]
      ["`**Sorted positions per key**
244 Shortest Word Distance II
981 Time Based Key-Value Store`"]
    Other designs
      ["`**Stacks with extra state**
155 Min Stack
232 Queue using Stacks
895 Maximum Frequency Stack`"]
      ["`**Trie inside**
588 In-Memory File System
745 Prefix and Suffix Search`"]
      ["`**Interview sketch**
631 Excel Sum Formula`"]
      ["`**Numbers over time or range**
295 Median from Data Stream ⇄
303 Range Sum Query
362 Design Hit Counter`"]
      ["`**Structure to text**
271 Encode and Decode Strings
297 Serialize Binary Tree`"]
```

Templates: [Design](notes/dsa_templates/design/) · [Simulation](notes/dsa_templates/simulation/) · [Math](notes/dsa_templates/math/) · [Bit manipulation](notes/dsa_templates/bit_manipulation/)

631 is an interview answer in `go/design/lld/excel.go`: it has the types but no formulas.

## Hello Interview's hierarchy

Every lesson and problem in [its code course](https://www.hellointerview.com/learn/code), in its order and with its names, as of 12-31-2026. The course page is a flat list, so a lesson's problems here are the ones that follow it. The last column says which branch above holds them; look there for the technique and for ○.

| Category | Lessons | Problems | Branch above |
|---|---|---|---|
| Two Pointers | Overview | 11 Container With Most Water · 167 Two Sum (Sorted Array) · 15 3-Sum · 611 Triangle Numbers · 283 Move Zeroes · 75 Sort Colors · 42 Trapping Rain Water | Two pointers; 42 in Monotonic stack |
| Sliding Window | Fixed Length Sliding Window | Maximum Sum of Subarrays of Size K · 1423 Max Points You Can Obtain From Cards · 2461 Max Sum of Distinct Subarrays Length k | Sliding window |
| | Variable Length Sliding Window | 3 Longest Substring Without Repeating Characters · 424 Longest Repeating Character Replacement | Sliding window |
| Intervals | Overview | 252 Can Attend Meetings · 57 Insert Interval · 435 Non-Overlapping Intervals · 56 Merge Intervals · 759 Employee Free Time | Intervals |
| Stack | Overview | 20 Valid Parentheses · 394 Decode String · 32 Longest Valid Parentheses | Stack |
| | Monotonic Stack | 739 Daily Temperatures · 84 Largest Rectangle in Histogram | Monotonic stack |
| Linked List | Overview | 141 Linked List Cycle · 234 Palindrome Linked List · 19 Remove Nth Node From End of List · 143 Reorder List · 24 Swap Nodes in Pairs | Linked list |
| Binary Search | Overview | 875 Apple Harvest (Koko Eating Bananas) · 33 Search in Rotated Sorted Array · 410 Split Array Largest Sum · 378 Kth Smallest Element in a Sorted Matrix · 1011 Minimum Shipping Capacity | Binary search |
| Heap | Overview | 215 Kth Largest Element in an Array · 973 K Closest Points to Origin · 658 Find K Closest Elements · 23 Merge K Sorted Lists · 295 Median from Data Stream | Heap; 658 in Binary search |
| Depth-First Search | Introduction, Fundamentals, Return Values | 104 Maximum Depth of Binary Tree · 112 Path Sum | Binary tree, recursive |
| | Passing Values Down and Helper Functions | 98 Validate Binary Search Tree · 563 Calculate Tilt · 543 Diameter of a Binary Tree · 113 Path Sum II · 687 Longest Univalue Path | Binary tree, recursive; 98 in Binary search tree |
| | Graphs Overview, Adjacency List | 133 Copy Graph · 261 Graph Valid Tree | Graph; 261 in Union find |
| | Matrices | 733 Flood Fill · 200 Number of Islands · 130 Surrounded Regions · 417 Pacific Atlantic Water Flow | DFS; 417 in BFS |
| Breadth-First Search | Introduction, Overview | Level Order Sum · 199 Rightmost Node · 103 Zigzag Level Order · 662 Maximum Width of Binary Tree | Binary tree, with a loop |
| | Graphs Overview | 1197 Minimum Knight Moves · 994 Rotting Oranges · 542 01-Matrix · 815 Bus Routes | BFS |
| Backtracking | Overview | 79 Word Search | Backtracking |
| | Solution Space Trees | 78 Subsets · 22 Generate Parentheses · 39 Combination Sum · 131 Palindrome Partitioning · 51 N-Queens | Backtracking |
| Graphs | Overview (topological sort) | 207 Course Schedule · 210 Course Schedule II | Topological sort |
| | Shortest Path Algorithms | 743 Network Delay Time · 787 Cheapest Flights Within K Stops · 1631 Path With Minimum Effort · 1334 Find City with Fewest Reachable | Shortest path |
| Dynamic Programming | Fundamentals, Solving a Question with Dynamic Programming | 338 Counting Bits · 91 Decode Ways · 62 Unique Paths · 221 Maximal Square · 300 Longest Increasing Subsequence · 139 Word Break · 1235 Maximum Profit in Job Scheduling · 256 Paint House · 265 Paint House II · 727 Minimum Window Subsequence | One dimension; 62, 221 and 727 in Two dimensions; 256 and 265 in State per step; 338 in Bit manipulation |
| Greedy Algorithms | Overview | 121 Best Time to Buy and Sell Stock · 134 Gas Station · 55 Jump Game · 45 Jump Game II · 763 Partition Labels | Greedy; 121 in State per step |
| Trie | Overview | 208 Implement Trie Methods · Prefix Matching | Trie |
| Prefix Sum | Overview | Count Vowels in Substrings · 560 Subarray Sum Equals K | Prefix sum |
| Matrices | none | 54 Spiral Matrix · 48 Rotate Image · 73 Set Matrix Zeroes | Matrix |

- Its 208 also asks for `delete`, which LeetCode's 208 and this repo's solution don't have.
- It solves 42 with two pointers and 658 with a heap; this repo uses a monotonic stack and a binary search.
