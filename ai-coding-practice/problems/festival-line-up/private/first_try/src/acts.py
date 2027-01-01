"""Acts that applied to play the festival."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Act:
    name: str
    members: frozenset
    fans: int


def load_acts(path):
    """Read a sheet with one act per line: name | fans | member, member, ..."""
    acts = []
    with open(path) as sheet:
        for line in sheet:
            if not line.strip():
                continue
            name, fans, members = line.split("|")
            acts.append(Act(name.strip(), frozenset(m.strip() for m in members.split(",")), int(fans)))
    return acts
