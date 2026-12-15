"""
Unit tests for trie.py — LeetCode 208 and 211
"""

import random
from itertools import product

import pytest

from dsa.trie.trie import Trie, WordDictionary


def random_word(rng: random.Random, alphabet: str, lo: int, hi: int) -> str:
    return "".join(rng.choice(alphabet) for _ in range(rng.randint(lo, hi)))


def matches_brute(words: list[str], pattern: str) -> bool:
    """Does pattern, where '.' matches any letter, match a word in words?"""
    return any(len(w) == len(pattern) and all(p in (".", c) for p, c in zip(pattern, w))
               for w in words)


def with_dots(rng: random.Random, word: str) -> str:
    """Replace up to two letters of word with '.'."""
    chars = list(word)
    for _ in range(rng.randint(0, 2)):
        chars[rng.randrange(len(chars))] = "."
    return "".join(chars)


# same cases as Test_Trie in go/dsa/trie/trie_test.go: words to insert,
# then (method, argument, want) checks
TRIE_CASES = {
    "empty_trie_search": ([], [("search", "anything", False), ("startsWith", "a", False)]),
    "single_char_word": (["a"], [("search", "a", True), ("search", "ab", False),
                                 ("startsWith", "a", True), ("startsWith", "b", False)]),
    "prefix_not_word": (["hello"], [("search", "hell", False), ("startsWith", "hell", True),
                                    ("startsWith", "hello", True), ("startsWith", "hellop", False)]),
    "multiple_words_common_prefix": (
        ["car", "card", "care", "careful"],
        [("search", "car", True), ("search", "card", True), ("search", "care", True),
         ("search", "careful", True), ("search", "ca", False), ("search", "cares", False),
         ("startsWith", "car", True), ("startsWith", "care", True), ("startsWith", "cards", False)]),
    "no_false_prefix_match": (
        ["abc"],
        [("search", "ab", False), ("search", "a", False), ("search", "abcd", False),
         ("startsWith", "a", True), ("startsWith", "ab", True), ("startsWith", "abc", True),
         ("startsWith", "abcd", False)]),
    "duplicate_insert": (["word", "word"], [("search", "word", True)]),
}


@pytest.mark.parametrize("words, checks", TRIE_CASES.values(), ids=TRIE_CASES.keys())
def test_Trie(words, checks):
    trie = Trie()
    for w in words:
        trie.insert(w)
    for method, arg, want in checks:
        assert getattr(trie, method)(arg) is want, (method, arg)


def test_Trie_leetcode_example():
    trie = Trie()
    trie.insert("apple")
    assert trie.search("apple")
    assert not trie.search("app")
    assert trie.startsWith("app")
    trie.insert("app")
    assert trie.search("app")


# same cases as Test_WordDictionary in go/dsa/trie/trie_test.go
WORD_DICTIONARY_CASES = {
    "leetcode_example": (["bad", "dad", "mad"],
                         [("pad", False), ("bad", True), (".ad", True), ("b..", True)]),
    "exact_match": (["word"], [("word", True), ("ward", False), ("wor", False), ("words", False)]),
    "single_wildcard": (["bad", "dad", "mad"],
                        [(".ad", True), ("b..", True), ("p..", False), ("ba", False)]),
    "all_wildcards": (["cat"], [("...", True), ("..", False), ("....", False)]),
    "wildcard_at_end": (["abc", "abd"], [("ab.", True), ("ab", False), ("ab..", False)]),
    "empty_dictionary": ([], [("a", False), (".", False)]),
    "multiple_wildcards": (["hello"], [("h....", True), (".e...", True), ("....o", True),
                                       (".....", True), ("h...", False), ("h.....", False)]),
}


@pytest.mark.parametrize("words, checks", WORD_DICTIONARY_CASES.values(),
                         ids=WORD_DICTIONARY_CASES.keys())
def test_WordDictionary(words, checks):
    wd = WordDictionary()
    for w in words:
        wd.addWord(w)
    for pattern, want in checks:
        assert wd.search(pattern) is want, pattern


def test_Trie_matches_brute():
    rng = random.Random(1)
    for _ in range(2000):
        trie, inserted = Trie(), []
        for _ in range(30):
            w = random_word(rng, "abc", 1, 5)
            op = rng.randrange(3)
            if op == 0:
                trie.insert(w)
                inserted.append(w)
            elif op == 1:
                assert trie.search(w) == (w in inserted), (w, inserted)
            else:
                assert trie.startsWith(w) == any(x.startswith(w) for x in inserted), (w, inserted)


def test_WordDictionary_matches_brute():
    rng = random.Random(2)
    for _ in range(2000):
        wd, added = WordDictionary(), []
        for _ in range(30):
            w = random_word(rng, "abc", 1, 5)
            if rng.random() < 0.5:
                wd.addWord(w)
                added.append(w)
            else:
                pattern = with_dots(rng, w)
                assert wd.search(pattern) == matches_brute(added, pattern), (pattern, added)


def test_Trie_large_inputs():
    rng = random.Random(3)

    # LeetCode's limits: words and prefixes up to 2000 letters
    trie = Trie()
    long = [random_word(rng, "ab", 2000, 2000) for _ in range(10)]
    for w in long:
        trie.insert(w)
    for w in long:
        assert trie.search(w)
        assert not trie.search(w[:1999])
        assert trie.startsWith(w[:1999])
        flipped = w[:1999] + ("b" if w[-1] == "a" else "a")
        assert trie.search(flipped) == (flipped in long)

    # and 3·10⁴ calls: 10⁴ of each, against sets of words and prefixes
    trie, words, prefixes = Trie(), set(), set()
    for _ in range(10000):
        w = random_word(rng, "abc", 1, 10)
        trie.insert(w)
        words.add(w)
        prefixes.update(w[:k] for k in range(1, len(w) + 1))
    for _ in range(10000):
        w = random_word(rng, "abc", 1, 10)
        assert trie.search(w) == (w in words), w
        assert trie.startsWith(w) == (w in prefixes), w


def test_WordDictionary_large_inputs():
    rng = random.Random(4)

    # LeetCode's limits: words up to 25 letters, at most 2 dots, 10⁴ calls
    wd, added = WordDictionary(), []
    for _ in range(5000):
        w = random_word(rng, "abc", 25, 25)
        wd.addWord(w)
        added.append(w)
    added_set = set(added)

    def expand(pattern: str) -> bool:
        """Try every letter at each dot and look the word up."""
        dots = [i for i, c in enumerate(pattern) if c == "."]
        chars = list(pattern)
        for letters in product("abcdefghijklmnopqrstuvwxyz", repeat=len(dots)):
            for i, c in zip(dots, letters):
                chars[i] = c
            if "".join(chars) in added_set:
                return True
        return False

    found = 0
    for i in range(5000):
        # half the queries come from added words
        w = rng.choice(added) if i % 2 == 0 else random_word(rng, "abc", 25, 25)
        pattern = with_dots(rng, w)
        want = expand(pattern)
        found += want
        assert wd.search(pattern) == want, pattern
    assert found > 2000
