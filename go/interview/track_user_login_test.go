package interview

import (
	"testing"
	"time"

	"github.com/stretchr/testify/assert"
)

// ── testUserLogin (demo function coverage) ────────────────────────────────────

func Test_testUserLogin(t *testing.T) {
	// testUserLogin() prints to stdout; calling it exercises its branches.
	testUserLogin()
}

// ── calculateStats ────────────────────────────────────────────────────────────
//
// "Now" is late in the evening west of UTC, when the UTC date is already
// tomorrow's: the 15-day window must follow the local calendar.

var loginNow = time.Date(2025, 9, 20, 23, 30, 0, 0, time.FixedZone("PDT", -7*60*60))

func daysAgo(n int) time.Time {
	return loginNow.AddDate(0, 0, -n)
}

func Test_calculateStats(t *testing.T) {
	testCases := []struct {
		name    string
		records []LoginRecord
		userID  string
		want    LoginStats
	}{
		{
			name:    "empty_records_returns_empty_map",
			records: []LoginRecord{},
			userID:  "", // no user to check
		},
		{
			name: "single_login_within_15_days",
			records: []LoginRecord{
				{"alice", daysAgo(1)},
			},
			userID: "alice",
			want: LoginStats{
				TotalLogins:   1,
				LongestStreak: 1,
				StreakPeriods: 0, // single day, no streak >= 2
			},
		},
		{
			name: "login_outside_15_days_not_counted_in_total",
			records: []LoginRecord{
				{"alice", daysAgo(20)}, // outside window
			},
			userID: "alice",
			want: LoginStats{
				TotalLogins:   0,
				LongestStreak: 1,
				StreakPeriods: 0,
			},
		},
		{
			name: "three_consecutive_days_streak",
			records: []LoginRecord{
				{"alice", daysAgo(3)},
				{"alice", daysAgo(2)},
				{"alice", daysAgo(1)},
			},
			userID: "alice",
			want: LoginStats{
				TotalLogins:   3,
				LongestStreak: 3,
				StreakPeriods: 1,
			},
		},
		{
			name: "two_separate_streaks_counted_separately",
			records: []LoginRecord{
				// Streak 1: days 10, 9, 8 (length 3)
				{"bob", daysAgo(10)},
				{"bob", daysAgo(9)},
				{"bob", daysAgo(8)},
				// gap at day 7
				// Streak 2: days 3, 2 (length 2)
				{"bob", daysAgo(3)},
				{"bob", daysAgo(2)},
			},
			userID: "bob",
			want: LoginStats{
				TotalLogins:   5,
				LongestStreak: 3,
				StreakPeriods: 2,
			},
		},
		{
			name: "duplicate_logins_on_same_day_deduplicated",
			records: []LoginRecord{
				{"carol", daysAgo(2)},
				{"carol", daysAgo(2)}, // same day, dedup'd
				{"carol", daysAgo(1)},
			},
			userID: "carol",
			want: LoginStats{
				TotalLogins:   2,
				LongestStreak: 2,
				StreakPeriods: 1,
			},
		},
		{
			name: "non_consecutive_days_no_streak_periods",
			records: []LoginRecord{
				{"dave", daysAgo(10)},
				{"dave", daysAgo(7)},
				{"dave", daysAgo(4)},
			},
			userID: "dave",
			want: LoginStats{
				TotalLogins:   3,
				LongestStreak: 1,
				StreakPeriods: 0,
			},
		},
		{
			name: "only_older_logins_total_zero_streak_still_counted",
			records: []LoginRecord{
				{"eve", daysAgo(16)}, // outside 15-day window
				{"eve", daysAgo(17)}, // outside 15-day window
			},
			userID: "eve",
			want: LoginStats{
				TotalLogins:   0,
				LongestStreak: 2,
				StreakPeriods: 1,
			},
		},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			result := calculateStats(tc.records, loginNow)

			if tc.userID == "" {
				assert.Empty(t, result)
				return
			}

			stats, ok := result[tc.userID]
			assert.True(t, ok, "user %s not found in result", tc.userID)
			assert.Equal(t, tc.want.TotalLogins, stats.TotalLogins, "TotalLogins mismatch")
			assert.Equal(t, tc.want.LongestStreak, stats.LongestStreak, "LongestStreak mismatch")
			assert.Equal(t, tc.want.StreakPeriods, stats.StreakPeriods, "StreakPeriods mismatch")
		})
	}
}

func Test_calculateStats_MultipleUsers(t *testing.T) {
	records := []LoginRecord{
		{"alice", daysAgo(2)},
		{"alice", daysAgo(1)},
		{"bob", daysAgo(5)},
	}

	result := calculateStats(records, loginNow)

	assert.Len(t, result, 2)

	alice := result["alice"]
	assert.Equal(t, 2, alice.TotalLogins)
	assert.Equal(t, 2, alice.LongestStreak)
	assert.Equal(t, 1, alice.StreakPeriods)

	bob := result["bob"]
	assert.Equal(t, 1, bob.TotalLogins)
	assert.Equal(t, 1, bob.LongestStreak)
	assert.Equal(t, 0, bob.StreakPeriods)
}

func Test_calculateStats_WindowEdge(t *testing.T) {
	for n, want := range map[int]int{0: 1, 13: 1, 14: 1, 15: 0} {
		stats := calculateStats([]LoginRecord{{"a", daysAgo(n)}}, loginNow)
		assert.Equal(t, want, stats["a"].TotalLogins, "%d days ago", n)
	}
}
