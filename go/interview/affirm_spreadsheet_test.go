package interview

import (
	"fmt"
	"os"
	"testing"

	"github.com/stretchr/testify/assert"
)

func createTempFile(t *testing.T, content string) string {
	t.Helper()
	f, err := os.CreateTemp("", "spreadsheet_test_*.txt")
	if err != nil {
		t.Fatalf("failed to create temp file: %v", err)
	}
	if _, err := f.WriteString(content); err != nil {
		t.Fatalf("failed to write temp file: %v", err)
	}
	f.Close()
	return f.Name()
}

const sampleCSV = `color	date	number
green	2001/02/23	8
purple	2006/05/11	1
white	2019/02/17	200
green	2002/02/23	28`

func TestFilter(t *testing.T) {
	filename := createTempFile(t, sampleCSV)
	defer os.Remove(filename)

	sheet, err := NewSpreadSheet(filename)
	if err != nil {
		t.Fatalf("failed to load spreadsheet: %v", err)
	}

	tests := []struct {
		name string
		pred Predicate
		want []Row
	}{
		{
			name: "color equals green",
			pred: mustPredicate(NewPredicate("color", "=", "green")),
			want: []Row{
				{"color": "green", "date": "2001/02/23", "number": "8"},
				{"color": "green", "date": "2002/02/23", "number": "28"},
			},
		},
		{
			name: "color not equals green",
			pred: mustPredicate(NewPredicate("color", "!=", "green")),
			want: []Row{
				{"color": "purple", "date": "2006/05/11", "number": "1"},
				{"color": "white", "date": "2019/02/17", "number": "200"},
			},
		},
		{
			name: "number less than 5",
			pred: mustPredicate(NewPredicate("number", "<", "5")),
			want: []Row{
				{"color": "purple", "date": "2006/05/11", "number": "1"},
			},
		},
		{
			name: "number greater than or equal to 8",
			pred: mustPredicate(NewPredicate("number", ">=", "8")),
			want: []Row{
				{"color": "green", "date": "2001/02/23", "number": "8"},
				{"color": "white", "date": "2019/02/17", "number": "200"},
				{"color": "green", "date": "2002/02/23", "number": "28"},
			},
		},
		{
			name: "date equals specific date",
			pred: mustPredicate(NewPredicate("date", "=", "2019/02/17")),
			want: []Row{
				{"color": "white", "date": "2019/02/17", "number": "200"},
			},
		},
		{
			name: "no match returns nil",
			pred: mustPredicate(NewPredicate("color", "=", "blue")),
			want: nil,
		},
		{
			name: "unknown column returns nil",
			pred: mustPredicate(NewPredicate("unknown", "=", "foo")),
			want: nil,
		},
		{
			name: "AND: green and number > 5",
			pred: AndPredicate{[]Predicate{
				mustPredicate(NewPredicate("color", "=", "green")),
				mustPredicate(NewPredicate("number", ">", "5")),
			}},
			want: []Row{
				{"color": "green", "date": "2001/02/23", "number": "8"},
				{"color": "green", "date": "2002/02/23", "number": "28"},
			},
		},
		{
			name: "OR: green or white",
			pred: OrPredicate{[]Predicate{
				mustPredicate(NewPredicate("color", "=", "green")),
				mustPredicate(NewPredicate("color", "=", "white")),
			}},
			want: []Row{
				{"color": "green", "date": "2001/02/23", "number": "8"},
				{"color": "white", "date": "2019/02/17", "number": "200"},
				{"color": "green", "date": "2002/02/23", "number": "28"},
			},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := sheet.Filter(tt.pred)
			if !rowsEqual(got, tt.want) {
				t.Errorf("\npred: %+v\ngot:  %+v\nwant: %+v", tt.pred, got, tt.want)
			}
		})
	}
}

func TestRun(t *testing.T) {
	testSpreadSheet()
}

func rowsEqual(a, b []Row) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if len(a[i]) != len(b[i]) {
			return false
		}
		for k, v := range a[i] {
			if b[i][k] != v {
				return false
			}
		}
	}
	return true
}

func Test_NumericPredicate_operators(t *testing.T) {
	testCases := []struct {
		op   string
		want [3]bool // for 4, 5 and 6 against 5
	}{
		{"<", [3]bool{true, false, false}},
		{"<=", [3]bool{true, true, false}},
		{">", [3]bool{false, false, true}},
		{">=", [3]bool{false, true, true}},
	}
	for _, tc := range testCases {
		for i, cell := range []string{"4", "5", "6"} {
			assert.Equal(t, tc.want[i], mustPredicate(NewPredicate("n", tc.op, "5")).Match(Row{"n": cell}), "%s %s 5", cell, tc.op)
		}
		assert.False(t, mustPredicate(NewPredicate("n", tc.op, "abc")).Match(Row{"n": "0"}), "0 %s abc", tc.op)
		assert.False(t, mustPredicate(NewPredicate("n", tc.op, "5")).Match(Row{"n": "abc"}), "abc %s 5", tc.op)
	}
}

func Test_NewPredicate_unknownOperator(t *testing.T) {
	for _, op := range []string{"==", "<>", "", " ="} {
		pred, err := NewPredicate("color", op, "green")
		assert.Nil(t, pred, op)
		assert.EqualError(t, err, fmt.Sprintf("unknown operator %q", op))
	}
}
