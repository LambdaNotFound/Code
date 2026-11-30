"""
Unit tests for bst_core.py — the BST class

The classes follow the Test_BST_* functions in go/dsa/bst/bst_core_test.go.
"""

import pytest

from dsa.bst.bst_core import BST, MAX_PRINT_HEIGHT
from dsa.utils import tree_to_vals

#       4
#      / \
#     2   6
#    / \ / \
#   1  3 5  7
SEVEN = [4, 2, 6, 1, 3, 5, 7]


def val_of(node):
    """A lookup's value, or None when it found nothing."""
    return None if node is None else node.val


class TestInsert:
    @pytest.mark.parametrize("vals, want", [
        ([5],                   [5]),
        ([5, 5],                [5]),  # duplicate ignored
        ([5, 4, 3, 2, 1],       [1, 2, 3, 4, 5]),  # left spine
        ([1, 2, 3, 4, 5],       [1, 2, 3, 4, 5]),  # right spine
        ([5, 3, 7, 1, 4, 6, 8], [1, 3, 4, 5, 6, 7, 8]),
        ([5, 3, 7, 3, 7, 5],    [3, 5, 7]),  # duplicates below the root
    ])
    def test_insert(self, vals, want):
        tree = BST()
        for val in vals:
            tree.insert(val)
        assert list(tree) == want
        assert len(tree) == len(want)
        assert tree.is_valid()

    def test_constructor_inserts_in_order(self):
        assert tree_to_vals(BST(SEVEN).root) == SEVEN
        assert tree_to_vals(BST(val for val in (2, 1, 3)).root) == [2, 1, 3]


class TestDelete:
    @pytest.mark.parametrize("vals, val, want", [
        (SEVEN,                1,  [4, 2, 6, None, 3, 5, 7]),  # leftmost leaf
        (SEVEN,                7,  [4, 2, 6, 1, 3, 5]),        # rightmost leaf
        (SEVEN,                3,  [4, 2, 6, 1, None, 5, 7]),  # interior leaf
        ([4, 2, 6, 1, 3, 5],   6,  [4, 2, 5, 1, 3]),           # only a left child
        ([4, 2, 6, 3, 5, 7],   2,  [4, 3, 6, None, None, 5, 7]),  # only a right child
        (SEVEN,                2,  [4, 3, 6, 1, None, 5, 7]),  # two children
        (SEVEN,                4,  [5, 2, 6, 1, 3, None, 7]),  # root, two children
        # the successor, 15, has a right child, which must be kept
        ([10, 5, 20, 15, 17],  10, [15, 5, 20, None, None, 17]),
        (SEVEN,                99, SEVEN),                     # not in the tree
        ([],                   5,  []),

        ([2, 1],               2,  [1]),                       # root, one child
        ([2],                  2,  []),                        # the only node
    ])
    def test_delete(self, vals, val, want):
        tree = BST(vals)
        tree.delete(val)
        assert tree_to_vals(tree.root) == want

    def test_delete_until_empty(self):
        tree = BST(SEVEN)
        for val in SEVEN:
            tree.delete(val)
            assert val not in tree
            assert tree.is_valid()
        assert not tree
        assert len(tree) == 0


class TestLookups:
    ODDS = [1, 3, 5, 7, 9]

    @pytest.mark.parametrize("method, target, want", [
        ("search", 5, 5),
        ("search", 4, None),
        ("search", 1, 1),
        ("search", 9, 9),

        ("floor", 5, 5),
        ("floor", 4, 3),
        ("floor", 1, 1),
        ("floor", 9, 9),
        ("floor", 100, 9),
        ("floor", 0, None),

        ("ceiling", 5, 5),
        ("ceiling", 4, 5),
        ("ceiling", 1, 1),
        ("ceiling", 0, 1),
        ("ceiling", 10, None),

        ("predecessor", 5, 3),
        ("predecessor", 9, 7),
        ("predecessor", 1, None),
        ("predecessor", 4, 3),

        ("successor", 5, 7),
        ("successor", 1, 3),
        ("successor", 9, None),
        ("successor", 4, 5),
    ])
    def test_lookup(self, method, target, want):
        tree = BST.from_sorted(self.ODDS)
        assert val_of(getattr(tree, method)(target)) == want
        assert getattr(BST(), method)(target) is None  # empty tree

    def test_contains(self):
        tree = BST.from_sorted(self.ODDS)
        assert [val for val in range(11) if val in tree] == self.ODDS
        assert 1 not in BST()

    def test_predecessor_and_successor_are_inverses(self):
        tree = BST.from_sorted(self.ODDS)
        for val in (3, 5, 7):
            assert tree.predecessor(tree.successor(val).val).val == val

    @pytest.mark.parametrize("tree, smallest, largest", [
        (BST(),                                  None, None),
        (BST([42]),                              42, 42),
        (BST.from_sorted([1, 2, 3, 4, 5, 6, 7]), 1, 7),
        (BST([1, 2, 3]),                         1, 3),  # the root is the min
    ])
    def test_min_max(self, tree, smallest, largest):
        assert val_of(tree.min()) == smallest
        assert val_of(tree.max()) == largest


class TestTraversals:
    @pytest.mark.parametrize("vals, inorder, preorder, postorder, level_order", [
        (SEVEN, [1, 2, 3, 4, 5, 6, 7], [4, 2, 1, 3, 6, 5, 7],
         [1, 3, 2, 5, 7, 6, 4], [[4], [2, 6], [1, 3, 5, 7]]),
        ([99], [99], [99], [99], [[99]]),
        ([], [], [], [], []),
    ])
    def test_traversals(self, vals, inorder, preorder, postorder, level_order):
        tree = BST(vals)
        assert list(tree) == inorder
        assert tree.preorder() == preorder
        assert tree.postorder() == postorder
        assert tree.level_order() == level_order

    def test_iteration_is_lazy_and_restartable(self):
        tree = BST(SEVEN)
        it = iter(tree)
        assert [next(it), next(it)] == [1, 2]
        assert list(tree) == [1, 2, 3, 4, 5, 6, 7]  # a new iterator starts over
        assert next(it) == 3


class TestHeightSize:
    @pytest.mark.parametrize("tree, height, size", [
        (BST(),                                  0, 0),
        (BST([1]),                               1, 1),
        (BST.from_sorted([1, 2, 3, 4, 5, 6, 7]), 3, 7),
        (BST([1, 2, 3, 4, 5]),                   5, 5),  # right-skewed
    ])
    def test_height_and_size(self, tree, height, size):
        assert tree.height() == height
        assert len(tree) == size
        assert bool(tree) is (size > 0)

    def test_size_after_delete(self):
        tree = BST.from_sorted([1, 2, 3, 4, 5])
        tree.delete(3)
        assert len(tree) == 4
        tree.delete(99)  # not in the tree
        assert len(tree) == 4

    def test_a_tree_holding_only_zero_is_not_empty(self):
        tree = BST([0])
        assert tree
        assert 0 in tree
        assert list(tree) == [0]


class TestFromLevelOrder:
    @pytest.mark.parametrize("vals, inorder, height", [
        ([],                 [],                    0),
        ([None],             [],                    0),
        ([5],                [5],                   1),
        ([2, 1, 3],          [1, 2, 3],             2),
        ([5, None, 7],       [5, 7],                2),  # no left child
        ([5, 3, None, 1],    [1, 3, 5],             3),  # no right child
        (SEVEN,              [1, 2, 3, 4, 5, 6, 7], 3),
    ])
    def test_from_level_order(self, vals, inorder, height):
        tree = BST.from_level_order(vals)
        assert list(tree) == inorder
        assert tree.height() == height
        assert tree.is_valid()
        assert tree_to_vals(tree.root) == (vals if tree else [])


class TestIsValid:
    def test_valid(self):
        assert BST().is_valid()
        assert BST([5, 3, 7, 1, 4, 6, 8]).is_valid()
        # Go's smallest and largest int; Python's ints have no such limits
        assert BST([0, -2**63, 2**63 - 1]).is_valid()

    @pytest.mark.parametrize("vals", [
        [2, 99, 3],              # left child greater than root
        [10, 5, 15, None, 12],   # 12 > 10, in the left subtree
        [1, 1],                  # duplicate
    ])
    def test_invalid(self, vals):
        assert not BST.from_level_order(vals).is_valid()


class TestStr:
    # Each drawing starts with a newline so its rows line up.
    @pytest.mark.parametrize("vals, want", [
        ([2, 1, 3], r"""
 2
/ \
1 3"""),
        (SEVEN, r"""
   4
  / \
 2   6
/ \ / \
1 3 5 7"""),
        ([1, 2, 3], r"""
   1
    \
     2
      \
      3"""),
        ([3, 2, 1], r"""
   3
  /
 2
/
1"""),
        ([20, 10, 30], r"""
  20
 /  \
10  30"""),
        ([40, 20, 60, 10, 30, 50, 70], r"""
      40
     /  \
  20      60
 /  \    /  \
10  30  50  70"""),
        ([200, 100, 300], r"""
   200
  /   \
100   300"""),
        ([5, -10, 100], r"""
    5
  /   \
-10   100"""),
    ])
    def test_drawing(self, vals, want):
        assert "\n" + str(BST(vals)) == want

    def test_empty_and_single_node(self):
        assert str(BST()) == "<empty>"
        assert str(BST([1])) == "1"

    def test_height_limit(self):
        tree = BST(range(MAX_PRINT_HEIGHT))
        assert len(str(tree).split("\n")) == 2 * MAX_PRINT_HEIGHT - 1
        tree.insert(MAX_PRINT_HEIGHT)
        assert str(tree) == "<tree too tall to print: height 11, limit 10>"

    def test_print(self, capsys):
        print(BST([5, 3, 7]))
        assert capsys.readouterr().out == " 5\n/ \\\n3 7\n"


def test_tree_taller_than_the_recursion_limit():
    n = 3_000
    tree = BST(range(n))  # sorted inserts make a right-leaning chain
    assert tree.height() == len(tree) == n
    assert tree.is_valid()
    assert tree.preorder() == list(range(n))
    assert tree.postorder() == list(reversed(range(n)))
    assert val_of(tree.floor(n)) == val_of(tree.max()) == n - 1
    assert val_of(tree.ceiling(n - 1)) == n - 1
    assert str(tree).startswith("<tree too tall")
    tree.delete(n - 1)
    assert n - 1 not in tree
