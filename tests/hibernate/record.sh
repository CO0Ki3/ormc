#!/bin/sh
# Writes down which SQL Hibernate sends, for the tests of ormc to compare with.
set -e
cd "$(dirname "$0")"
./gradlew --console=plain -q :run:installDist
loads() {
    java -cp 'run/build/install/run/lib/*' shop.loads.Main "$@"
}
for database in MySQL PostgreSQL; do
    end=$(echo $database | tr '[:upper:]' '[:lower:]').sql
    run/build/install/run/bin/run $database > "expected.$end"
    # What follows a query, one at a time and with batches turned on.
    loads $database > "expected.loads.$end"
    loads $database 10 > "expected.batches.$end"
done
