#!/bin/sh
# Writes down which SQL Exposed sends, for the tests of ormc to compare with.
set -e
cd "$(dirname "$0")"
./gradlew --console=plain -q installDist
for database in mysql postgresql; do
    build/install/exposed/bin/exposed $database > "expected.$database.sql"
done
