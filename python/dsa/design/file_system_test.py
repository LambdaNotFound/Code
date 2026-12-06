"""
Unit tests for file_system.py — LeetCode 588
"""

from dsa.design.file_system import FileSystem

# same cases as Test_FileSystem in go/dsa/design/file_system_test.go


def test_ls_root_empty():
    assert FileSystem().ls("/") == []


def test_mkdir_creates_nested_directories():
    fs = FileSystem()
    fs.mkdir("/a/b/c")
    assert fs.ls("/") == ["a"]
    assert fs.ls("/a") == ["b"]
    assert fs.ls("/a/b") == ["c"]


def test_add_content_creates_and_appends():
    fs = FileSystem()
    fs.addContentToFile("/a/file.txt", "hello")
    assert fs.readContentFromFile("/a/file.txt") == "hello"
    fs.addContentToFile("/a/file.txt", " world")
    assert fs.readContentFromFile("/a/file.txt") == "hello world"


def test_ls_directory_returns_sorted_children():
    fs = FileSystem()
    for name in ("z", "a", "m"):
        fs.mkdir(f"/a/{name}")
    assert fs.ls("/a") == ["a", "m", "z"]


def test_ls_on_file_returns_filename():
    fs = FileSystem()
    fs.addContentToFile("/a/file.txt", "data")
    assert fs.ls("/a/file.txt") == ["file.txt"]


def test_leetcode_example():
    fs = FileSystem()
    assert fs.ls("/") == []
    fs.mkdir("/a/b/c")
    fs.addContentToFile("/a/b/c/d", "hello")
    assert fs.ls("/") == ["a"]
    assert fs.readContentFromFile("/a/b/c/d") == "hello"
    assert fs.ls("/a/b/c") == ["d"]


def test_file_at_root_lists_beside_directories():
    fs = FileSystem()
    fs.mkdir("/b")
    fs.addContentToFile("/a", "x")
    fs.addContentToFile("/c", "y")
    assert fs.ls("/") == ["a", "b", "c"]
    assert fs.ls("/a") == ["a"]


def test_mkdir_beside_existing_directory_keeps_its_contents():
    fs = FileSystem()
    fs.addContentToFile("/a/b/f", "data")
    fs.mkdir("/a/c")
    assert fs.ls("/a") == ["b", "c"]
    assert fs.readContentFromFile("/a/b/f") == "data"


def test_nested_dirs_and_file():
    fs = FileSystem()
    fs.mkdir("/a/b/c")
    fs.addContentToFile("/a/b/file.txt", "hello")
    assert fs.ls("/a/b") == ["c", "file.txt"]
    assert fs.readContentFromFile("/a/b/file.txt") == "hello"


def test_traverse_returns_none_for_missing_path_without_create():
    assert FileSystem()._traverse("/nonexistent", create=False) is None
