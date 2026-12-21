package interview

import (
	"fmt"
	"testing"

	"github.com/stretchr/testify/assert"
)

// assertSize checks a *int size, where want < 0 means nil (no such file).
func assertSize(t *testing.T, want int, got *int) {
	t.Helper()
	if want < 0 {
		assert.Nil(t, got)
		return
	}
	if assert.NotNil(t, got) {
		assert.Equal(t, want, *got)
	}
}

// ── FileSystem ────────────────────────────────────────────────────────────────

func Test_FileSystem(t *testing.T) {
	fs := NewFileSystem()
	assert.Empty(t, fs.ListFiles())

	assert.True(t, fs.AddFile("b.txt", 10))
	assert.True(t, fs.AddFile("a.txt", 10))
	assert.True(t, fs.AddFile("big.txt", 50))
	assert.False(t, fs.AddFile("a.txt", 99), "a duplicate name is refused")
	assertSize(t, 10, fs.GetFileSize("a.txt"))
	assertSize(t, -1, fs.GetFileSize("missing"))

	// size descending, then name ascending
	assert.Equal(t, []string{"big.txt(50)", "a.txt(10)", "b.txt(10)"}, fs.ListFiles())

	assert.True(t, fs.DeleteFile("big.txt"))
	assert.False(t, fs.DeleteFile("big.txt"))
	assertSize(t, -1, fs.GetFileSize("big.txt"))
	assert.Equal(t, []string{"a.txt(10)", "b.txt(10)"}, fs.ListFiles())
}

// ── ProgressiveFS ─────────────────────────────────────────────────────────────

func Test_ProgressiveFS_AddGetDelete(t *testing.T) {
	fs := NewProgressiveFS()
	assert.True(t, fs.AddFile("a", 5))
	assert.False(t, fs.AddFile("a", 6))
	assertSize(t, 5, fs.GetFileSize("a"))
	assertSize(t, -1, fs.GetFileSize("b"))
	assert.True(t, fs.DeleteFile("a"))
	assert.False(t, fs.DeleteFile("a"))
	assertSize(t, -1, fs.GetFileSize("a"))
}

func Test_ProgressiveFS_GetFileSize_isASnapshot(t *testing.T) {
	fs := NewProgressiveFS()
	fs.AddFile("a", 10)
	before := fs.GetFileSize("a")
	fs.CompressFile("a")
	assertSize(t, 10, before)
	assertSize(t, 5, fs.GetFileSize("a"))
}

func Test_ProgressiveFS_FindFiles(t *testing.T) {
	fs := NewProgressiveFS()
	fs.AddFile("img_b.png", 10)
	fs.AddFile("img_a.png", 10)
	fs.AddFile("img_c.png", 30)
	fs.AddFile("img_d.jpg", 40)
	fs.AddFile("doc.png", 50)

	testCases := []struct {
		name, prefix, suffix string
		want                 []string
	}{
		{"prefix_and_suffix", "img_", ".png", []string{"img_c.png(30)", "img_a.png(10)", "img_b.png(10)"}},
		{"prefix_only", "img_", "", []string{"img_d.jpg(40)", "img_c.png(30)", "img_a.png(10)", "img_b.png(10)"}},
		{"suffix_only", "", ".jpg", []string{"img_d.jpg(40)"}},
		{"no_match", "zip", "", []string{}},
	}
	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.want, fs.FindFiles(tc.prefix, tc.suffix))
		})
	}
}

func Test_ProgressiveFS_UserCapacity(t *testing.T) {
	fs := NewProgressiveFS()
	assert.True(t, fs.AddUser("u", 100))
	assert.False(t, fs.AddUser("u", 500), "a duplicate user is refused")

	assert.False(t, fs.AddFileByUser("nobody", "a", 1))
	assert.True(t, fs.AddFileByUser("u", "a", 60))
	assert.False(t, fs.AddFileByUser("u", "a", 1), "a duplicate name is refused")
	assert.False(t, fs.AddFileByUser("u", "b", 41), "one over capacity")
	assert.True(t, fs.AddFileByUser("u", "b", 40), "exactly at capacity")

	// Deleting an owned file frees its owner's capacity.
	assert.True(t, fs.DeleteFile("a"))
	assert.True(t, fs.AddFileByUser("u", "c", 60))

	// A file with no owner counts against nobody.
	assert.True(t, fs.AddFile("free", 1000))
}

func Test_ProgressiveFS_UpdateCapacity(t *testing.T) {
	newFS := func() *ProgressiveFS {
		fs := NewProgressiveFS()
		fs.AddUser("u", 100)
		fs.AddFileByUser("u", "small", 10)
		fs.AddFileByUser("u", "tieA", 30)
		fs.AddFileByUser("u", "tieB", 30)
		fs.AddFile("unowned", 999)
		return fs
	}
	testCases := []struct {
		capacity, removed int
		left              []string
	}{
		{200, 0, []string{"tieA(30)", "tieB(30)", "small(10)"}},
		{70, 0, []string{"tieA(30)", "tieB(30)", "small(10)"}},
		{69, 1, []string{"tieA(30)", "small(10)"}}, // the later name goes first
		{10, 2, []string{"small(10)"}},
		{0, 3, []string{}},
	}
	for _, tc := range testCases {
		t.Run(fmt.Sprintf("capacity_%d", tc.capacity), func(t *testing.T) {
			fs := newFS()
			assertSize(t, tc.removed, fs.UpdateCapacity("u", tc.capacity))
			assertSize(t, 999, fs.GetFileSize("unowned"))
			fs.DeleteFile("unowned")
			assert.Equal(t, tc.left, fs.FindFiles("", ""))
		})
	}

	t.Run("unknown_user", func(t *testing.T) {
		assert.Nil(t, newFS().UpdateCapacity("nobody", 1))
	})
	t.Run("new_capacity_applies_to_later_files", func(t *testing.T) {
		fs := newFS()
		fs.UpdateCapacity("u", 71)
		assert.False(t, fs.AddFileByUser("u", "x", 2))
		assert.True(t, fs.AddFileByUser("u", "x", 1))
	})
}

func Test_ProgressiveFS_CopyFile(t *testing.T) {
	fs := NewProgressiveFS()
	fs.AddUser("u", 100)
	fs.AddFileByUser("u", "a", 50)
	fs.AddFile("free", 500)

	assert.False(t, fs.CopyFile("missing", "x"))
	assert.False(t, fs.CopyFile("a", "free"), "the target name is taken")
	assert.True(t, fs.CopyFile("free", "free2"), "no owner, so no capacity to check")
	assert.True(t, fs.CopyFile("a", "a2"), "exactly at capacity")
	assert.False(t, fs.CopyFile("a", "a3"), "the owner is full")
	assertSize(t, 50, fs.GetFileSize("a2"))

	// The copy belongs to the same owner, so evicting reaches it too.
	assertSize(t, 2, fs.UpdateCapacity("u", 0))
	assertSize(t, -1, fs.GetFileSize("a2"))
}

func Test_ProgressiveFS_Compress(t *testing.T) {
	t.Run("round_trip_of_an_odd_size", func(t *testing.T) {
		fs := NewProgressiveFS()
		fs.AddFile("a", 7)
		assert.False(t, fs.DecompressFile("a"), "not compressed yet")
		assert.True(t, fs.CompressFile("a"))
		assert.False(t, fs.CompressFile("a"), "already compressed")
		assertSize(t, 3, fs.GetFileSize("a"))
		assert.True(t, fs.DecompressFile("a"))
		assertSize(t, 7, fs.GetFileSize("a"))
		assert.False(t, fs.CompressFile("missing"))
		assert.False(t, fs.DecompressFile("missing"))
	})
	t.Run("a_copy_of_a_compressed_file_is_compressed", func(t *testing.T) {
		fs := NewProgressiveFS()
		fs.AddFile("a", 100)
		fs.CompressFile("a")
		assert.True(t, fs.CopyFile("a", "b"))
		assert.False(t, fs.CompressFile("b"), "it would shrink twice")
		assert.True(t, fs.DecompressFile("b"))
		assertSize(t, 100, fs.GetFileSize("b"))
		assertSize(t, 50, fs.GetFileSize("a"))
	})
	t.Run("decompressing_respects_the_owners_capacity", func(t *testing.T) {
		fs := NewProgressiveFS()
		fs.AddUser("u", 100)
		fs.AddFileByUser("u", "a", 80)
		fs.CompressFile("a")
		fs.AddFileByUser("u", "b", 21)
		assert.False(t, fs.DecompressFile("a"), "80 + 21 is over 100")
		assertSize(t, 40, fs.GetFileSize("a"))

		fs.DeleteFile("b")
		fs.AddFileByUser("u", "b", 20)
		assert.True(t, fs.DecompressFile("a"), "80 + 20 just fits")
		assertSize(t, 80, fs.GetFileSize("a"))
	})
}

// ── FileServer ────────────────────────────────────────────────────────────────

func Test_FileServer_UploadGetCopy(t *testing.T) {
	fs := NewFileServer()
	fs.FileUpload("a", 5)
	assertSize(t, 5, fs.FileGet("a"))
	assertSize(t, -1, fs.FileGet("missing"))
	assert.Panics(t, func() { fs.FileUpload("a", 6) })

	fs.FileCopy("a", "b")
	assertSize(t, 5, fs.FileGet("b"))
	assert.Panics(t, func() { fs.FileCopy("missing", "c") })

	fs.FileUpload("c", 9)
	fs.FileCopy("c", "b") // overwrites
	assertSize(t, 9, fs.FileGet("b"))
}

func Test_FileServer_TTL(t *testing.T) {
	fs := NewFileServer()
	fs.FileUploadAt(10, "a", 5, 3)
	assertSize(t, 5, fs.FileGetAt(12, "a"))
	assertSize(t, -1, fs.FileGetAt(13, "a")) // gone at exactly 10 + 3

	assert.Panics(t, func() { fs.FileUploadAt(12, "a", 6, 0) }, "still alive")
	fs.FileCopyAt(12, "a", "copy")
	assert.Panics(t, func() { fs.FileCopyAt(13, "a", "late") }, "the source has expired")
	assertSize(t, 5, fs.FileGetAt(1000, "copy")) // a copy gets no TTL

	assert.Equal(t, []string{"a", "copy"}, fs.FileSearchAt(12, ""))
	assert.Equal(t, []string{"copy"}, fs.FileSearchAt(13, ""))

	fs.FileUploadAt(13, "a", 6, 0) // an expired name can be reused
	assertSize(t, 6, fs.FileGetAt(1000, "a"))
}

func Test_FileServer_Search(t *testing.T) {
	fs := NewFileServer()
	assert.Empty(t, fs.FileSearch(""))
	for i := 0; i < 12; i++ {
		fs.FileUpload(fmt.Sprintf("f%02d", i), i/2) // sizes 0 0 1 1 ... 5 5
	}
	fs.FileUpload("other", 100)
	assert.Equal(t,
		[]string{"f10", "f11", "f08", "f09", "f06", "f07", "f04", "f05", "f02", "f03"},
		fs.FileSearch("f"))
}

func Test_FileServer_Rollback(t *testing.T) {
	t.Run("undoes_later_changes", func(t *testing.T) {
		fs := NewFileServer()
		fs.FileUploadAt(1, "a", 1, 0)
		fs.FileUploadAt(5, "b", 2, 0)
		fs.FileCopyAt(6, "b", "a")
		fs.Rollback(5)
		assertSize(t, 1, fs.FileGetAt(7, "a"))
		assertSize(t, 2, fs.FileGetAt(7, "b"))
		fs.Rollback(4)
		assertSize(t, -1, fs.FileGetAt(7, "b"))
	})
	t.Run("an_undone_change_stays_undone", func(t *testing.T) {
		fs := NewFileServer()
		fs.FileUploadAt(1, "a", 1, 0)
		fs.FileUploadAt(5, "b", 2, 0)
		fs.Rollback(3)
		fs.Rollback(6)
		assertSize(t, 1, fs.FileGetAt(6, "a"))
		assertSize(t, -1, fs.FileGetAt(6, "b"))
	})
	t.Run("a_live_file_keeps_its_expiry", func(t *testing.T) {
		fs := NewFileServer()
		fs.FileUploadAt(1, "a", 1, 10)
		fs.Rollback(5)
		assertSize(t, 1, fs.FileGetAt(10, "a"))
		assertSize(t, -1, fs.FileGetAt(11, "a"))
	})
	t.Run("an_expired_file_stays_gone", func(t *testing.T) {
		fs := NewFileServer()
		fs.FileUploadAt(1, "a", 1, 2)
		fs.Rollback(3)
		assertSize(t, -1, fs.FileGetAt(3, "a"))
		assertSize(t, -1, fs.FileGetAt(0, "a")) // dropped, not just hidden
	})
	t.Run("before_the_first_snapshot_does_nothing", func(t *testing.T) {
		fs := NewFileServer()
		fs.Rollback(5)
		fs.FileUploadAt(10, "a", 1, 0)
		fs.Rollback(9)
		assertSize(t, 1, fs.FileGetAt(10, "a"))
	})
}

// Rollback(t) must leave what replaying only the uploads up to t would.
func Test_FileServer_Rollback_matchesReplay(t *testing.T) {
	type upload struct{ at, ttl int }
	uploads := []upload{{1, 0}, {2, 3}, {4, 1}, {4, 9}, {7, 2}, {8, 0}}
	name := func(i int) string { return fmt.Sprintf("f%d", i) }

	for back := 1; back <= 12; back++ {
		rolled, replayed := NewFileServer(), NewFileServer()
		for i, u := range uploads {
			rolled.FileUploadAt(u.at, name(i), i+1, u.ttl)
			if u.at <= back {
				replayed.FileUploadAt(u.at, name(i), i+1, u.ttl)
			}
		}
		rolled.Rollback(back)
		for now := back; now <= 20; now++ {
			assert.Equal(t, replayed.FileSearchAt(now, ""), rolled.FileSearchAt(now, ""),
				"rollback to %d, read at %d", back, now)
		}
	}
}
