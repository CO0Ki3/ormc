#!/bin/sh
# Writes down which SQL jOOQ sends, for the tests of ormc to compare with.
set -e
cd "$(dirname "$0")"
./gradlew --console=plain -q installDist
for database in MYSQL POSTGRES; do
    end=$(echo $database | tr '[:upper:]' '[:lower:]' | sed 's/^postgres$/postgresql/').sql
    build/install/jooq/bin/jooq $database > "expected.$end"
done
