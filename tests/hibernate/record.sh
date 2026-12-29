#!/bin/sh
# Writes down which SQL Hibernate sends, for the tests of ormc to compare with.
set -e
cd "$(dirname "$0")"
./gradlew --console=plain -q :run:installDist
for database in MySQL PostgreSQL; do
    file=expected.$(echo $database | tr '[:upper:]' '[:lower:]').sql
    run/build/install/run/bin/run $database > "$file"
done
