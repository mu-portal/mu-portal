---
paths:
  - "**/*.rs"
  - "**/*.py"
  - "**/*.sh"
---

# Read a column by its name

Read a column or a field by its name, never by its number. If somebody adds or moves a column, a number points at another value, and nothing fails when the types fit.

- SQL: write `row.get("origin_seq")`, not `row.get(10)`. Give a computed or ambiguous column an alias in the query.
- Output of a verb in a test: use one helper that takes the line apart into a struct with named fields. The helper fails if the count of the columns is not the expected one. A test then reads `row.hash`.
- If a read by name is measurably too slow on a hot path, find the numbers one time for each statement, and keep the names in the code.

The rule does not cover a query with one column, such as `SELECT count(*)` or a `PRAGMA`. It also does not cover a test whose subject is the place itself, such as a row or a cell of the screen.
