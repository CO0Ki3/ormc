#!/bin/sh
# Writes down which SQL some versions of Exposed before 1.0 send, since they write rows in other ways.
set -e
cd "$(dirname "$0")"
for version in 0.41.1 0.56.0 0.61.0; do
    ./gradlew --console=plain -q -Pexposed=$version installDist
    for database in mysql postgresql; do
        (cd .. && old/build/install/exposed-old/bin/exposed-old $database) > "expected.$version.$database.sql"
    done
done
