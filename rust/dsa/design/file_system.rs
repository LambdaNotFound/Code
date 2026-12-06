//! LeetCode design problems: in-memory file system

use std::collections::HashMap;

/**
 * 588. Design In-Memory File System
 *
 * Design a data structure that simulates an in-memory file system.
 *
 * ls(path): if path is a file path, returns a list holding only that file's
 * name; if it is a directory path, returns the names of the files and
 * directories in it, in lexicographic order.
 * mkdir(path): makes the directory, and any missing directories above it.
 * addContentToFile(filePath, content): creates the file with content if it
 * does not exist, and otherwise appends content to it.
 * readContentFromFile(filePath): returns the file's content.
 *
 * Paths are absolute and end without "/" unless the path is "/". Names are
 * lowercase letters. Content is 1 to 50 characters, so a node with content is
 * a file and a node without is a directory.
 *
 * Example:
 * ls("/") → []
 * mkdir("/a/b/c")
 * addContentToFile("/a/b/c/d", "hello")
 * ls("/") → ["a"]
 * readContentFromFile("/a/b/c/d") → "hello"
 *
 * Trie of path parts: each node maps a name to its child. Go's traverse
 * takes a create flag; here find reads through & and find_or_create writes
 * through &mut, because one function can't return both.
 *
 * Time: O(m) to walk a path of m characters; ls adds O(k log k) to sort k names;
 * add_content_to_file adds O(c) to copy the c characters of the file
 * Space: O(total path parts + total content)
 * translated from go/dsa/design/file_system.go
 */
#[derive(Default)]
pub struct FileSystem {
    root: Node,
}

impl FileSystem {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ls(&self, path: String) -> Vec<String> {
        let node = self.find(&path).expect("ls on an existing path");
        if !node.content.is_empty() {
            // a file: just its name
            return vec![path.rsplit('/').next().unwrap_or_default().to_string()];
        }
        let mut names: Vec<String> = node.children.keys().cloned().collect();
        names.sort_unstable();
        names
    }

    pub fn mkdir(&mut self, path: String) {
        self.find_or_create(&path);
    }

    pub fn add_content_to_file(&mut self, file_path: String, content: String) {
        self.find_or_create(&file_path).content.push_str(&content); // append, not overwrite
    }

    pub fn read_content_from_file(&self, file_path: String) -> String {
        self.find(&file_path)
            .expect("an existing file")
            .content
            .clone()
    }

    /// The node at path, or None if part of it is missing.
    fn find(&self, path: &str) -> Option<&Node> {
        let mut node = &self.root;
        for part in path.split('/').filter(|part| !part.is_empty()) {
            node = node.children.get(part)?;
        }
        Some(node)
    }

    /// The node at path, creating any missing nodes along the way.
    fn find_or_create(&mut self, path: &str) -> &mut Node {
        let mut node = &mut self.root;
        for part in path.split('/').filter(|part| !part.is_empty()) {
            node = node.children.entry(part.to_string()).or_default();
        }
        node
    }
}

#[derive(Default)]
struct Node {
    children: HashMap<String, Node>, // dirname/filename → child node
    content: String,                 // non-empty only for files
}

/**
 * Tests: Go's cases from go/dsa/design/file_system_test.go.
 */
#[cfg(test)]
mod tests {
    use super::*;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn mkdir_and_ls() {
        let mut fs = FileSystem::new();
        assert_eq!(fs.ls("/".into()), names(&[]));
        fs.mkdir("/a/b/c".into());
        assert_eq!(fs.ls("/".into()), names(&["a"]));
        assert_eq!(fs.ls("/a".into()), names(&["b"]));
        assert_eq!(fs.ls("/a/b".into()), names(&["c"]));

        let mut fs = FileSystem::new();
        for name in ["z", "a", "m"] {
            fs.mkdir(format!("/a/{name}"));
        }
        assert_eq!(fs.ls("/a".into()), names(&["a", "m", "z"]));
    }

    #[test]
    fn add_content_creates_and_appends() {
        let mut fs = FileSystem::new();
        fs.add_content_to_file("/a/file.txt".into(), "hello".into());
        assert_eq!(fs.read_content_from_file("/a/file.txt".into()), "hello");
        fs.add_content_to_file("/a/file.txt".into(), " world".into());
        assert_eq!(
            fs.read_content_from_file("/a/file.txt".into()),
            "hello world"
        );
        assert_eq!(fs.ls("/a/file.txt".into()), names(&["file.txt"]));
    }

    #[test]
    fn leetcode_example() {
        let mut fs = FileSystem::new();
        assert_eq!(fs.ls("/".into()), names(&[]));
        fs.mkdir("/a/b/c".into());
        fs.add_content_to_file("/a/b/c/d".into(), "hello".into());
        assert_eq!(fs.ls("/".into()), names(&["a"]));
        assert_eq!(fs.read_content_from_file("/a/b/c/d".into()), "hello");
        assert_eq!(fs.ls("/a/b/c".into()), names(&["d"]));
    }

    #[test]
    fn files_and_directories_list_together() {
        let mut fs = FileSystem::new();
        fs.mkdir("/b".into());
        fs.add_content_to_file("/a".into(), "x".into());
        fs.add_content_to_file("/c".into(), "y".into());
        assert_eq!(fs.ls("/".into()), names(&["a", "b", "c"]));
        assert_eq!(fs.ls("/a".into()), names(&["a"]));

        let mut fs = FileSystem::new();
        fs.add_content_to_file("/a/b/f".into(), "data".into());
        fs.mkdir("/a/c".into());
        assert_eq!(fs.ls("/a".into()), names(&["b", "c"]));
        assert_eq!(fs.read_content_from_file("/a/b/f".into()), "data");

        let mut fs = FileSystem::new();
        fs.mkdir("/a/b/c".into());
        fs.add_content_to_file("/a/b/file.txt".into(), "hello".into());
        assert_eq!(fs.ls("/a/b".into()), names(&["c", "file.txt"]));
    }

    #[test]
    fn find_returns_none_for_missing_path() {
        assert!(FileSystem::new().find("/nonexistent").is_none());
    }
}
