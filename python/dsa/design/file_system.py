"""
LeetCode design problems: in-memory file system

translated from go/dsa/design/file_system.go
"""

"""
588. Design In-Memory File System

Design a data structure that simulates an in-memory file system.

ls(path): if path is a file path, returns a list holding only that file's
name; if it is a directory path, returns the names of the files and
directories in it, in lexicographic order.
mkdir(path): makes the directory, and any missing directories above it.
addContentToFile(filePath, content): creates the file with content if it
does not exist, and otherwise appends content to it.
readContentFromFile(filePath): returns the file's content.

Paths are absolute and end without "/" unless the path is "/". Names are
lowercase letters. Content is 1 to 50 characters, so a node with content is
a file and a node without is a directory.

Example:
ls("/") → []
mkdir("/a/b/c")
addContentToFile("/a/b/c/d", "hello")
ls("/") → ["a"]
readContentFromFile("/a/b/c/d") → "hello"

Trie of path parts: each node maps a name to its child.

Time: O(m) to walk a path of m characters; ls adds O(k log k) to sort k names;
addContentToFile adds O(c) to copy the c characters of the file
Space: O(total path parts + total content)
translated from go/dsa/design/file_system.go
"""


class _Node:
    __slots__ = ("children", "content")

    def __init__(self) -> None:
        self.children: dict[str, _Node] = {}  # dirname/filename → child node
        self.content = ""  # non-empty only for files


class FileSystem:
    def __init__(self):
        self.root = _Node()

    def ls(self, path: str) -> list[str]:
        node = self._traverse(path, create=False)
        if node.content:  # a file: just its name
            return [path.rsplit("/", 1)[-1]]
        return sorted(node.children)

    def mkdir(self, path: str) -> None:
        self._traverse(path, create=True)

    def addContentToFile(self, filePath: str, content: str) -> None:
        self._traverse(filePath, create=True).content += content  # append, not overwrite

    def readContentFromFile(self, filePath: str) -> str:
        return self._traverse(filePath, create=False).content

    def _traverse(self, path: str, create: bool) -> _Node | None:
        """The node at path, creating missing nodes when create is set; None if absent."""
        node = self.root
        if path == "/":
            return node
        for part in path[1:].split("/"):  # strip the leading "/"
            if part not in node.children:
                if not create:
                    return None
                node.children[part] = _Node()
            node = node.children[part]
        return node
