#!/bin/sh
# Writes down which SQL GORM sends, for the tests of ormc to compare with.
set -e
cd "$(dirname "$0")"
for database in mysql postgresql; do
    go run ./run $database > expected.$database.sql
done
