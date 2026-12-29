// Calls every query with every combination of arguments, and prints the SQL that GORM sends.
package main

import (
	"context"
	"fmt"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"

	"gorm.io/driver/mysql"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
	"gorm.io/gorm/logger"

	"shop.example/gorm/shop"
)

func main() {
	database := &fake{}
	connection := open(database)
	var dialect gorm.Dialector
	switch os.Args[1] {
	case "mysql":
		dialect = mysql.New(mysql.Config{Conn: connection})
	case "postgresql":
		dialect = postgres.New(postgres.Config{Conn: connection})
	default:
		panic("no such database: " + os.Args[1])
	}
	db, err := gorm.Open(dialect, &gorm.Config{Logger: logger.Discard})
	if err != nil {
		panic(err)
	}
	for _, target := range []any{shop.NewShapes(db), shop.NewSearch(db), shop.NewWrites(db), shop.NewMore(db), shop.NewChecks(db)} {
		value := reflect.ValueOf(target)
		// They come in the order of their names.
		for i := range value.NumMethod() {
			name := value.Type().Elem().Name() + "." + value.Type().Method(i).Name
			call(name, value.Method(i), database)
		}
	}
}

var modes = []mode{
	{}, {empty: true, idle: true}, {idle: true}, {empty: true}, {fails: 1}, {fails: 2}, {fails: 3},
}

func call(name string, method reflect.Value, database *fake) {
	all := map[string]bool{}
	var types []reflect.Type
	for i := range method.Type().NumIn() {
		types = append(types, method.Type().In(i))
	}
	var problem any
	for _, arguments := range combinations(name, types) {
		// A function can go on in another way if it finds nothing, changes nothing or fails.
		for _, database.mode = range modes {
			database.sent = nil
			for _, result := range method.Call(arguments) {
				if err, ok := result.Interface().(error); ok {
					problem = err
				}
			}
			for _, sql := range database.sent {
				all[clean(sql)] = true
			}
		}
	}
	if len(all) == 0 {
		panic(fmt.Sprintf("%s sent nothing: %v", name, problem))
	}
	if os.Getenv("PROBLEMS") != "" && problem != nil {
		fmt.Fprintln(os.Stderr, name, problem)
	}
	var sorted []string
	for sql := range all {
		sorted = append(sorted, sql)
	}
	slices.Sort(sorted)
	fmt.Println("-- " + name)
	fmt.Println(strings.Join(sorted, "\n"))
}

// The name of a savepoint is a random number.
var savepoint = regexp.MustCompile(`\bsp[0-9]+$`)

func clean(sql string) string {
	return savepoint.ReplaceAllString(sql, "sp")
}

func combinations(name string, types []reflect.Type) [][]reflect.Value {
	all := [][]reflect.Value{nil}
	for _, t := range types {
		var longer [][]reflect.Value
		for _, start := range all {
			for _, value := range values(name, t) {
				longer = append(longer, append(slices.Clone(start), value))
			}
		}
		all = longer
	}
	return all
}

func values(name string, t reflect.Type) []reflect.Value {
	of := func(values ...any) []reflect.Value {
		var all []reflect.Value
		for _, value := range values {
			all = append(all, reflect.ValueOf(value).Convert(t))
		}
		return all
	}
	switch {
	case t == reflect.TypeFor[context.Context]():
		return []reflect.Value{reflect.ValueOf(context.Background())}
	case t == reflect.TypeFor[shop.OrderStatus]():
		return of("", shop.Placed, shop.Paid, shop.Shipped, shop.Cancelled)
	case t == reflect.TypeFor[[]string]():
		return of([]string{}, []string{"a"})
	case t == reflect.TypeFor[map[string]any]():
		return of(map[string]any{"name": "a"})
	case t.Kind() == reflect.Pointer && t.Elem().Kind() == reflect.Struct && strings.HasPrefix(name, "Checks."):
		// A new one and one with a key.
		known := reflect.New(t.Elem())
		for _, key := range []string{"ID", "Id"} {
			if field := known.Elem().FieldByName(key); field.IsValid() {
				field.SetUint(3)
			}
		}
		all := []reflect.Value{reflect.New(t.Elem()), known}
		if t == reflect.TypeFor[*shop.Vendor]() {
			all = append(all, reflect.ValueOf(&shop.Vendor{
				Market:  &shop.Market{},
				License: shop.License{Serial: "a"},
				Goods:   []shop.Good{{Kind: "a"}},
				Labels:  []shop.Label{{Word: "a"}},
			}))
		}
		return all
	case t.Kind() == reflect.Pointer:
		all := []reflect.Value{reflect.Zero(t)}
		for _, value := range values(name, t.Elem()) {
			pointer := reflect.New(t.Elem())
			pointer.Elem().Set(value)
			all = append(all, pointer)
		}
		return all
	case t.Kind() == reflect.Struct:
		var fields []reflect.Type
		for i := range t.NumField() {
			fields = append(fields, t.Field(i).Type)
		}
		var all []reflect.Value
		for _, parts := range combinations(name, fields) {
			value := reflect.New(t).Elem()
			for i, part := range parts {
				value.Field(i).Set(part)
			}
			all = append(all, value)
		}
		return all
	case t == reflect.TypeFor[[]uint]():
		return of([]uint(nil), []uint{}, []uint{1}, []uint{1, 2})
	case t.Kind() == reflect.Bool:
		return of(false, true)
	case t.Kind() == reflect.String && strings.HasPrefix(name, "Checks."):
		// Some functions ask for one of these.
		return of("", "a", "age", "kind", "bad")
	case t.Kind() == reflect.String:
		return of("", "a")
	case t.Kind() == reflect.Int:
		return of(-1, 0, 1, 2)
	case t.Kind() == reflect.Int64, t.Kind() == reflect.Uint:
		return of(0, 1)
	}
	panic("no values for " + t.String())
}
