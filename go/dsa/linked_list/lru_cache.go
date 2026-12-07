package linkedlist

import "container/list"

/**
 * 146. LRU Cache
 *
 * container/list is a doubly linked list with element handles. The map holds
 * each key's element; the front is the most recently used and the back the
 * least. MoveToFront and Remove are O(1) given the element.
 * design/lru_cache.go writes the doubly linked list by hand.
 *
 * Time: O(1) average for Get and Put
 * Space: O(capacity)
 */
type LRUCache struct {
	list     *list.List
	capacity int
	cache    map[int]*list.Element // key → its element, whose Value is an entry
}

func Constructor(capacity int) LRUCache {
	return LRUCache{
		list:     list.New(),
		capacity: capacity,
		cache:    make(map[int]*list.Element),
	}
}

type entry struct {
	key, val int
}

func (l *LRUCache) Get(key int) int {
	e, found := l.cache[key]
	if !found {
		return -1
	}
	l.list.MoveToFront(e)
	return e.Value.(entry).val
}

func (l *LRUCache) Put(key int, value int) {
	if e, found := l.cache[key]; found {
		e.Value = entry{key: key, val: value}
		l.list.MoveToFront(e)
		return
	}

	l.cache[key] = l.list.PushFront(entry{key: key, val: value})
	if l.list.Len() > l.capacity {
		last := l.list.Remove(l.list.Back()).(entry) // the least recently used
		delete(l.cache, last.key)
	}
}
