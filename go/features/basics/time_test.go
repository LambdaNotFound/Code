package basics

import (
	"testing"
	"time"

	"github.com/stretchr/testify/assert"
)

// time.RFC3339     // "2006-01-02T15:04:05Z07:00"
// time.RFC3339Nano // "2006-01-02T15:04:05.999999999Z07:00"
// time.DateTime    // "2006-01-02 15:04:05"  (Go 1.20+)
// time.DateOnly    // "2006-01-02"           (Go 1.20+)
// time.TimeOnly    // "15:04:05"             (Go 1.20+)

/*
Why it's easy to remember
The reference values count up: 1 2 3 4 5 6 7
month   = 1   (January)
day     = 2
hour    = 3   (15 in 24h)
minute  = 4   (04)
second  = 5   (05)
year    = 6   (2006)
zone    = 7   (-0700: the reference time is Mon Jan 2 15:04:05 MST 2006,
               01/02 03:04:05PM '06 -0700)
The weekday has no number: it is always Mon (Monday).
*/

// parse_date reads a slash-separated date such as "2001/02/23", and returns
// the zero time.Time for anything else. Each layout in Test_dateLayouts writes
// the reference date in another shape.
func parse_date(str string) time.Time {
	t, _ := time.Parse("2006/01/02", str) // slash separated
	return t
}

func Test_parse_date(t *testing.T) {
	assert.True(t, parse_date("2001/02/23").Equal(time.Date(2001, time.February, 23, 0, 0, 0, 0, time.UTC)))
	assert.True(t, parse_date("2001-02-23").IsZero(), "dashes don't match the layout")
	assert.True(t, parse_date("2001/02/30").IsZero(), "February has no 30th")
}

func Test_dateLayouts(t *testing.T) {
	tests := []struct{ layout, value string }{
		{"2006/01/02", "2001/02/23"},   // slash separated
		{"2006-01-02", "2001-02-23"},   // dash separated
		{"01-02-2006", "02-23-2001"},   // mm-dd-yyyy
		{"2006 01 02", "2001 02 23"},   // space separated
		{"Jan 02 2006", "Feb 23 2001"}, // named month
		{time.DateOnly, "2001-02-23"},  // the named constant for dash separated
	}
	want := time.Date(2001, time.February, 23, 0, 0, 0, 0, time.UTC)
	for _, tc := range tests {
		got, err := time.Parse(tc.layout, tc.value)
		assert.NoError(t, err, tc.layout)
		assert.True(t, got.Equal(want), "%s parsed %q as %v", tc.layout, tc.value, got)
	}
}

// The reference time printed in any layout gives back that layout, which is
// how the numbers 1 to 7 above line up.
func Test_referenceTime(t *testing.T) {
	ref := time.Date(2006, time.January, 2, 15, 4, 5, 0, time.FixedZone("MST", -7*60*60))
	assert.Equal(t, "01/02 03:04:05PM '06 -0700", ref.Format("01/02 03:04:05PM '06 -0700"))
	assert.Equal(t, "Mon Jan 2 15:04:05 MST 2006", ref.Format("Mon Jan 2 15:04:05 MST 2006"))
	assert.Equal(t, "Mon Jan  2 15:04:05 MST 2006", ref.Format(time.UnixDate), "UnixDate's _2 pads the day with a space")
	assert.Equal(t, time.Monday, ref.Weekday())
	assert.Equal(t, "2006-01-02T15:04:05-07:00", ref.Format(time.RFC3339))
	assert.Equal(t, "2006-01-02 15:04:05", ref.Format(time.DateTime))
	assert.Equal(t, "2006-01-02", ref.Format(time.DateOnly))
	assert.Equal(t, "15:04:05", ref.Format(time.TimeOnly))
}
