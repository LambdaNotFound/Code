package interview

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

func Test_InMemoryDBV1_SetGetDelete(t *testing.T) {
	db := NewInMemoryDBV1()
	assert.Nil(t, db.Get("k", "f"))
	assert.False(t, db.Delete("k", "f"), "no such key")

	db.Set("k", "f", "old")
	db.Set("k", "f", "new")
	db.Set("k2", "f", "other")
	if got := db.Get("k", "f"); assert.NotNil(t, got) {
		assert.Equal(t, "new", *got)
	}
	assert.Nil(t, db.Get("k", "missing"))
	assert.False(t, db.Delete("k", "missing"), "no such field")

	assert.True(t, db.Delete("k", "f"))
	assert.False(t, db.Delete("k", "f"))
	assert.Nil(t, db.Get("k", "f"))
	assert.NotNil(t, db.Get("k2", "f"))
}

func Test_InMemoryDBV1_Scan(t *testing.T) {
	db := NewInMemoryDBV1()
	db.Set("k", "ab", "3")
	db.Set("k", "b", "4")
	db.Set("k", "a", "1")
	db.Set("other", "a", "9")

	assert.Equal(t, []string{"a(1)", "ab(3)", "b(4)"}, db.Scan("k"))
	assert.Equal(t, []string{"a(1)", "ab(3)"}, db.ScanByPrefix("k", "a"))
	assert.Empty(t, db.ScanByPrefix("k", "z"))
	assert.Empty(t, db.Scan("missing"))
	assert.Empty(t, db.ScanByPrefix("missing", "a"))
}

// ' ' and '!' sort before '(', so sorting "field(value)" strings would put
// "a b" and "a!" ahead of "a".
func Test_InMemoryDB_ScanOrdersByField(t *testing.T) {
	want := []string{"a(1)", "a b(2)", "a!(3)"}

	v1, v2 := NewInMemoryDBV1(), NewInMemoryDB()
	for _, kv := range [][2]string{{"a!", "3"}, {"a b", "2"}, {"a", "1"}} {
		v1.Set("k", kv[0], kv[1])
		v2.Set("k", kv[0], kv[1])
	}
	assert.Equal(t, want, v1.Scan("k"))
	assert.Equal(t, want, v2.Scan("k"))
}
