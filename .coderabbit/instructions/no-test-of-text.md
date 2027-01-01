---
id: no-test-of-text
name: No Rust test of a text
paths:
  - "crates/**/*.rs"
---

Apply the part "What the tests cover" of `docs/src/content/docs/contributing/build.md`. Flag a test, a test helper or an include that does one of these things:

- It opens or lists a file in one of the skipped paths that `.github/workflows/ci.yml` names, such as a page, a script, `hk.pkl` or a workflow of a release.
- It checks that a page, a note or a spec holds some text, a heading, a link or a table.
- It compares a text that people write with the code.
- It runs a tool that the project does not own, to prove a setting or the behavior of that tool.

Name the file that the test reads. If the test is about a text, propose to remove it, because a review covers the text. If it is about a script, a workflow, a task or a setting, propose to write it in Python in `scripts/`, as `docs/src/content/docs/contributing/scripts.md` says. If the text must follow the code, propose to generate it and to compare it in `mise run docs:check`.

Do not flag a test that reads a configuration file outside the skipped paths, such as `mise.toml`. Do not flag a test that writes its own made-up file into a temporary directory. Do not ask for a new test of a document.
