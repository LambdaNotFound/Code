package design

import (
	"sort"
	"strings"
)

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
 * Trie of path parts: each node maps a name to its child.
 *
 * Time: O(m) to walk a path of m characters; ls adds O(k log k) to sort k names;
 * addContentToFile adds O(c) to copy the c characters of the file
 * Space: O(total path parts + total content)
 */

func (fs *FileSystem) AddContentToFile(filePath string, content string) {
	node := fs.traverse(filePath, true)
	node.content += content // append, not overwrite
}

func (fs *FileSystem) ReadContentFromFile(filePath string) string {
	node := fs.traverse(filePath, false)
	return node.content
}

func (fs *FileSystem) Mkdir(path string) {
	fs.traverse(path, true) // create nodes along path
}

func (fs *FileSystem) Ls(path string) []string {
	node := fs.traverse(path, false)

	// if path is a file → return just the filename
	if node.isFile() {
		parts := strings.Split(path, "/")
		return []string{parts[len(parts)-1]}
	}

	// if path is a dir → return sorted children names
	names := []string{}
	for name := range node.children { // key, val := range node.children
		names = append(names, name)
	}
	sort.Strings(names)
	return names
}

// navigate to the node at path, optionally creating nodes along the way
func (fs *FileSystem) traverse(path string, create bool) *TrieNode {
	node := fs.root
	if path == "/" {
		return node
	}
	parts := strings.Split(path[1:], "/") // strip leading "/"
	for _, part := range parts {
		if node.children[part] == nil {
			if !create {
				return nil
			}
			node.children[part] = newNode()
		}
		node = node.children[part]
	}
	return node
}

type FileSystem struct {
	root *TrieNode
}

func ConstructorFileSystem() FileSystem {
	return FileSystem{root: newNode()}
}

type TrieNode struct {
	children map[string]*TrieNode // dirname/filename → child node
	content  string               // non-empty only for files
}

func newNode() *TrieNode {
	return &TrieNode{children: make(map[string]*TrieNode)}
}

func (n *TrieNode) isFile() bool {
	return n.content != "" // files have content, dirs don't
}
