// Package fixture reads the tab-separated fixture files of tests/fixtures.
package fixture

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

// Table is one fixture file: the column names and the rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a fixture file. It skips the lines that start with '#', takes the first other
// line as the column names and refuses a row with another field count.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // the path is a fixture file named by a test
	if err != nil {
		return nil, err
	}
	t := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		switch {
		case t.Columns == nil:
			t.Columns = fields
		case len(fields) != len(t.Columns):
			return nil, fmt.Errorf("%s: line %d has %d fields, want %d", path, i+1, len(fields), len(t.Columns))
		default:
			t.Rows = append(t.Rows, fields)
		}
	}
	return t, nil
}

// Col gives the index of the column name, or -1 if there is none.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a field. For "-" (no value) and "*" (any value) ok is false.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" || field == "*" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a comma-separated list of numbers.
func Floats(field string) ([]float64, error) {
	parts := strings.Split(field, ",")
	out := make([]float64, 0, len(parts))
	for _, p := range parts {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
	return out, nil
}
