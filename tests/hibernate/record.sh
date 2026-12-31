#!/bin/sh
# Writes down which SQL Hibernate sends, for the tests of ormc to compare with.
set -e
cd "$(dirname "$0")"
./gradlew --console=plain -q :run:installDist
other() {
    java -cp 'run/build/install/run/lib/*' "$@"
}
for database in MySQL PostgreSQL; do
    end=$(echo $database | tr '[:upper:]' '[:lower:]').sql
    run/build/install/run/bin/run $database > "expected.$end"
    # Conditions that a loop adds, by how many rounds it has.
    other shop.loops.Main $database > "expected.loops.$end"
    # What follows a query, one at a time and with batches turned on.
    other shop.loads.Main $database > "expected.loads.$end"
    other shop.loads.Main $database 10 > "expected.batches.$end"
    # Every kind of association in every clause.
    other shop.loads.Kinds $database > "expected.kinds.$end"
    # What is sent without a query, for each kind of entity and each state of the object.
    other shop.saves.Main $database > "expected.saves.$end"
    # A service with the transactions of Spring.
    other shop.flows.Main $database > "expected.flows.$end"
    # In which order services send their statements, and from which line.
    other shop.flushes.Main $database > "expected.flushes.$end"
done
