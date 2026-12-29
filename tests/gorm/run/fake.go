package main

import (
	"context"
	"database/sql"
	"database/sql/driver"
	"errors"
	"io"
	"regexp"
	"strings"
	"time"
)

// A connection that writes down what it gets, and answers every query with the same row.
type fake struct {
	sent []string
	mode
}

// What happens to the statements of a function. An insert always adds a row.
type mode struct {
	// Queries find nothing.
	empty bool
	// Changes reach no row.
	idle bool
	// The number of the statement that fails.
	fails int
}

func (f *fake) finds(sql string) bool {
	return !f.empty || strings.HasPrefix(sql, "INSERT")
}

func (f *fake) problem() error {
	if len(f.sent) == f.fails {
		return errors.New("it fails")
	}
	return nil
}

func open(f *fake) *sql.DB {
	db := sql.OpenDB(f)
	// A function can use the database next to its transaction.
	db.SetMaxOpenConns(0)
	return db
}

func (f *fake) Connect(context.Context) (driver.Conn, error) { return f, nil }
func (f *fake) Driver() driver.Driver                        { return f }
func (f *fake) Open(string) (driver.Conn, error)             { return f, nil }
func (f *fake) Close() error                                 { return nil }
func (f *fake) Begin() (driver.Tx, error)                    { return f, nil }
func (f *fake) Commit() error                                { return nil }
func (f *fake) Rollback() error                              { return nil }

func (f *fake) Prepare(string) (driver.Stmt, error) {
	panic("nothing is prepared")
}

// The type of an argument does not matter.
func (f *fake) CheckNamedValue(*driver.NamedValue) error { return nil }

func (f *fake) ExecContext(_ context.Context, sql string, _ []driver.NamedValue) (driver.Result, error) {
	f.sent = append(f.sent, sql)
	if err := f.problem(); err != nil {
		return nil, err
	}
	if !f.idle || strings.HasPrefix(sql, "INSERT") {
		return one{}, nil
	}
	return driver.RowsAffected(0), nil
}

// The answer to a change of one row.
type one struct{}

func (one) LastInsertId() (int64, error) { return 1, nil }
func (one) RowsAffected() (int64, error) { return 1, nil }

func (f *fake) QueryContext(_ context.Context, sql string, _ []driver.NamedValue) (driver.Rows, error) {
	if sql == "SELECT VERSION()" {
		return &rows{names: []string{"version"}, version: true}, nil
	}
	f.sent = append(f.sent, sql)
	if err := f.problem(); err != nil {
		return nil, err
	}
	return &rows{names: columns(sql), done: !f.finds(sql)}, nil
}

type rows struct {
	names   []string
	version bool
	done    bool
}

func (r *rows) Columns() []string { return r.names }
func (r *rows) Close() error      { return nil }

func (r *rows) Next(values []driver.Value) error {
	if r.done {
		return io.EOF
	}
	r.done = true
	for i, name := range r.names {
		switch {
		case r.version:
			values[i] = "8.4.0"
		case name == "deleted_at":
			values[i] = nil
		case strings.HasSuffix(name, "_at"):
			values[i] = time.Unix(0, 0)
		case name == "status":
			values[i] = "PAID"
		default:
			values[i] = int64(1)
		}
	}
	return nil
}

var list = regexp.MustCompile(`(?is)^\s*SELECT\s+(?:DISTINCT\s+)?(.*?)\s+FROM\s|\sRETURNING\s+(.*)$`)
var last = regexp.MustCompile("(\\w+)[`\"]?$")

// The names of the columns. What `*` stands for is only as much as an association needs.
func columns(sql string) []string {
	found := list.FindStringSubmatch(sql)
	if found == nil {
		return []string{"id"}
	}
	var names []string
	depth, start := 0, 0
	text := found[1] + found[2] + ","
	for i, c := range text {
		switch {
		case c == '(':
			depth++
		case c == ')':
			depth--
		case c == ',' && depth == 0:
			part := strings.TrimSpace(text[start:i])
			start = i + 1
			if strings.HasSuffix(part, "*") {
				names = append(names, "id", "customer_id", "order_id", "code", "tag_code", "vendor_id", "label_id", "region_id")
			} else if name := last.FindStringSubmatch(part); name != nil {
				names = append(names, name[1])
			} else {
				names = append(names, "value")
			}
		}
	}
	return names
}
