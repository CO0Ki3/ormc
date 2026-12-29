#!/bin/sh
# Writes down which SQL SQLAlchemy sends, for the tests of ormc to compare with.
set -e
cd "$(dirname "$0")"
if ! cmp -s requirements.txt .venv/requirements.txt; then
    rm -rf .venv
    python3 -m venv .venv
    .venv/bin/pip install -q --disable-pip-version-check -r requirements.txt
    cp requirements.txt .venv/requirements.txt
fi
for database in mysql postgresql; do
    .venv/bin/python -B record.py $database > expected.$database.sql
done
# When something is sent does not depend on the database.
.venv/bin/python -B record.py mysql cases > expected.cases.sql
