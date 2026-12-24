---
id: no-test-of-text
name: No Rust test of a text
paths:
  - "crates/**/*.rs"
---

Apply the part "What the tests cover" of `docs/src/content/docs/contributing/build.md`. Flag a test, a test helper or an include that does one of these things:

- It opens or lists a file under one of the `skippedPaths` of `hk.pkl`.
- It checks that a page, a note or a spec holds some text, a heading, a link or a table.
- It compares a text that people write with the code.
- It runs a tool that the project does not own, to prove a setting or the behavior of that tool.

Name the file that the test reads. Propose to remove the test, because a review covers the text. If the text must follow the code, propose to generate it and to compare it in `mise run docs:check`.

Do not flag a test that reads a configuration file outside `skippedPaths`, such as `mise.toml` or a workflow. Do not flag a test that writes its own made-up file into a temporary directory. Do not ask for a new test of a document.
