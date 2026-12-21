package interview

import (
	"sort"
	"strings"
)

/**
 * InMemoryDBV1 — level 1 baseline of the in-memory key/field/value store
 * (see InMemoryDB in codesignal_in_memory_db2.go for the TTL + backup levels).
 *
 * Storage: two-level map, records[key][field] = value. No ordering is
 * maintained on write; Scan/ScanByPrefix build and sort their output
 * on read via the shared formatAndSort helper.
 *
 * Complexity: Set/Get/Delete are O(1) average (map access). Scan and
 * ScanByPrefix are O(f log f) where f is the number of fields under key,
 * dominated by sorting the fields.
 */
type InMemoryDBV1 struct {
	records map[string]map[string]string // key -> field -> value

}

func NewInMemoryDBV1() *InMemoryDBV1 {
	return &InMemoryDBV1{
		records: make(map[string]map[string]string),
	}
}

func (db *InMemoryDBV1) Set(key, field, value string) {
	if _, ok := db.records[key]; !ok {
		db.records[key] = make(map[string]string)
	}
	db.records[key][field] = value
}

func (db *InMemoryDBV1) Get(key, field string) *string {
	rec, ok := db.records[key]
	if !ok {
		return nil
	}
	val, ok := rec[field]
	if !ok {
		return nil
	}
	return &val
}

func (db *InMemoryDBV1) Delete(key, field string) bool {
	rec, ok := db.records[key]
	if !ok {
		return false
	}
	if _, ok := rec[field]; !ok {
		return false
	}
	delete(rec, field)
	return true
}

func (db *InMemoryDBV1) Scan(key string) []string {
	rec, ok := db.records[key]
	if !ok {
		return []string{}
	}
	return formatAndSort(rec, "")
}

func (db *InMemoryDBV1) ScanByPrefix(key, prefix string) []string {
	rec, ok := db.records[key]
	if !ok {
		return []string{}
	}
	return formatAndSort(rec, prefix)
}

// shared helper
func formatAndSort(rec map[string]string, prefix string) []string {
	fields := make([]string, 0, len(rec))
	for field := range rec {
		if strings.HasPrefix(field, prefix) {
			fields = append(fields, field)
		}
	}
	// Sort the fields, not the formatted strings: ' ' and '!' come before '(',
	// so "a b(2)" would sort ahead of "a(1)".
	sort.Strings(fields)

	var result []string
	for _, field := range fields {
		result = append(result, field+"("+rec[field]+")")
	}
	return result
}
