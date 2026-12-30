#!/bin/sh
# Writes down which SQL Drizzle sends, for the tests of ormc to compare with.
set -e
cd "$(dirname "$0")"
npm ci --ignore-scripts --no-audit --no-fund --silent
for database in mysql postgresql sqlite; do
    npx tsc --customConditions $database
    node --conditions=$database run.ts $database > expected.$database.sql
done
