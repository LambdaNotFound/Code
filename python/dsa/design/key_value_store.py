"""
Transactional key-value store (not a LeetCode problem)

BEGIN        → push a new layer onto the stack
COMMIT       → merge the top layer into the one below, or into base when it is the last
ROLLBACK     → discard the top layer
GET          → search layers top to bottom and return the first hit; a delete mark is a miss
SET/DELETE   → write to the top layer, or straight to base with no transaction open

A delete inside a transaction can't just remove the key from the top layer,
because a lower layer or base may still hold it. So the layer records a
delete mark (None), get stops at it, and the last commit turns it into a
real delete from base.

Time: set, delete, begin, rollback O(1); get O(d) with d open transactions;
commit O(k) for the k keys written in the top layer
Space: O(keys in base + keys written across open layers)
translated from go/dsa/design/key_value_store.go
"""


class KVStore:
    def __init__(self):
        self.base: dict[str, str] = {}
        self.layers: list[dict[str, str | None]] = []  # transaction stack; None marks a delete

    def begin(self) -> None:
        self.layers.append({})

    def rollback(self) -> None:
        if not self.layers:
            raise RuntimeError("no active transaction")
        self.layers.pop()

    def commit(self) -> None:
        if not self.layers:
            raise RuntimeError("no active transaction")
        top = self.layers.pop()
        if self.layers:
            self.layers[-1].update(top)  # delete marks carry down too
            return
        for key, val in top.items():
            if val is None:
                self.base.pop(key, None)
            else:
                self.base[key] = val

    def set(self, key: str, val: str) -> None:
        (self.layers[-1] if self.layers else self.base)[key] = val

    def get(self, key: str) -> str | None:
        """The key's value, or None when it is missing or deleted."""
        for layer in reversed(self.layers):  # the first layer that mentions the key decides
            if key in layer:
                return layer[key]
        return self.base.get(key)

    def delete(self, key: str) -> None:
        if self.layers:
            self.layers[-1][key] = None
        else:
            self.base.pop(key, None)
