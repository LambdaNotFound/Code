package interview

import (
	"fmt"
	"strings"
	"sync"
	"testing"

	"github.com/stretchr/testify/assert"
)

func setupLoanManager() *LoanManager {
	webLogs := []string{
		"2025-09-03,Web,uuid1,100",
		"2025-09-05,Mobile,uuid1,200",
		"2025-08-07,Mobile,uuid2,50",
	}
	storeLogs := []string{
		"2025-09-02,Store,uuid1,150",
		"2025-09-04,Store,uuid4,200",
		"2025-09-06,Web,uuid2,80",
	}
	return NewLoanManager(webLogs, storeLogs)
}

func Test_LoanManager_EstablishedUsers(t *testing.T) {
	lm := setupLoanManager()

	// uuid1: 3 loan types (Web, Mobile, Store), 3 dates → established
	assert.True(t, lm.EstablishedUsers["uuid1"])
	// uuid2: 2 loan types (Mobile, Web), 2 dates → established
	assert.True(t, lm.EstablishedUsers["uuid2"])
	// uuid4: 1 loan type (Store), 1 date → NOT established
	assert.False(t, lm.EstablishedUsers["uuid4"])
}

func Test_LoanManager_Score(t *testing.T) {
	lm := setupLoanManager()
	// uuid1: min=100, max=200, types={Web, Mobile, Store}

	tests := []struct {
		userID   string
		loanType string
		amount   float64
		want     int
		desc     string
	}{
		{"uuid1", "Web", 150, 100, "known type + within [min,max]: +50+50"},
		{"uuid1", "Web", 95, 40, "known type + within ±10%: +50-10"},
		{"uuid1", "Crypto", 280, -20, "unknown type + within ±40%: 0-20"},
		{"uuid1", "Web", 500, 50, "known type + outside all tiers: +50+0"},
		{"uuid4", "Web", 100, 0, "non-established user always scores 0"},
	}

	for _, tt := range tests {
		t.Run(tt.desc, func(t *testing.T) {
			assert.Equal(t, tt.want, lm.Score(tt.userID, tt.loanType, tt.amount))
		})
	}
}

// Tests below expose the bug on line 104:
//   stats.ByLoanDate[date] = append(stats.ByLoanType[loanType], entry)
// should be:
//   stats.ByLoanDate[date] = append(stats.ByLoanDate[date], entry)

// A single entry on a date should produce exactly one entry in BtLoanDate.
// The bug appends to the already-updated ByLoanType slice, duplicating the entry.
func Test_ByLoanDate_single_entry_no_duplicate(t *testing.T) {
	lm := NewLoanManager([]string{
		"2025-09-03,Web,uuid1,100",
		"2025-09-04,Mobile,uuid1,200", // second date to make uuid1 established
	})

	entries := lm.userStats["uuid1"].ByLoanDate["2025-09-03"]
	assert.Len(t, entries, 1)
	assert.Equal(t, "Web", entries[0].LoanType)
	assert.Equal(t, 100.0, entries[0].Amount)
}

// Two loan types on the same date should both appear in ByLoanDate for that date.
// The bug reassigns ByLoanDate[date] from the second type's slice, losing the first.
func Test_ByLoanDate_multiple_types_same_date(t *testing.T) {
	lm := NewLoanManager([]string{
		"2025-09-03,Web,uuid1,100",
		"2025-09-03,Mobile,uuid1,200", // same date, different type
		"2025-09-04,Store,uuid1,150",  // second date to make uuid1 established
	})

	entries := lm.userStats["uuid1"].ByLoanDate["2025-09-03"]
	assert.Len(t, entries, 2)

	types := map[string]bool{}
	for _, e := range entries {
		types[e.LoanType] = true
	}
	assert.True(t, types["Web"], "Web entry missing from BtLoanDate")
	assert.True(t, types["Mobile"], "Mobile entry missing from BtLoanDate")
}

func Test_LoanManager_streamedLines(t *testing.T) {
	lm := NewLoanManager()
	lm.Ingest("2025-09-03,Web,u,100")
	assert.Equal(t, 0, lm.Score("u", "Web", 100))
	lm.Ingest("2025-09-04,Web,u,100")
	assert.False(t, lm.EstablishedUsers["u"], "two dates, but one loan type")
	lm.Ingest("2025-09-04,Store,u,200")
	assert.Equal(t, 100, lm.Score("u", "Web", 100))

	lm.Ingest("not a log line")
	lm.Ingest("2025-09-05,Web,u,lots")
	assert.Equal(t, 100.0, lm.userStats["u"].MinAmount)
}

func Test_LoanManager_concurrentIngestAndScore(t *testing.T) {
	lm := NewLoanManager()
	var wg sync.WaitGroup
	for i := 0; i < 50; i++ {
		wg.Add(2)
		go func() {
			defer wg.Done()
			lm.Ingest(fmt.Sprintf("2025-09-%02d,type%d,u,%d", 1+i%28, i%3, 100+i))
		}()
		go func() {
			defer wg.Done()
			lm.Score("u", "type1", 120)
		}()
	}
	wg.Wait()
	assert.Equal(t, 100, lm.Score("u", "type1", 149))
}

func Test_Parse(t *testing.T) {
	lm := Parse(strings.NewReader("2025-09-03,Web,u,100\n2025-09-04,Store,u,200\n"))
	assert.True(t, lm.EstablishedUsers["u"])
	assert.Equal(t, -20+50, lm.Score("u", "Web", 60))
}
