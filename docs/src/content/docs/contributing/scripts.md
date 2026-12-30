---
title: Scripts and their tests
description: How to write a Python script of the project and a test for it.
sidebar:
  order: 13
---

Some work of the project is done by scripts and not by `mu`. For example, a script stops a release that has no passed Rust check, and another one makes the pictures of the site. Such a script is Python, and [pytest](https://docs.pytest.org) runs its tests. The tests need no build of `mu`.

Two kinds of script are not Python. A script that uses the packages of the site is JavaScript, because the site brings Node. A few lines that start other programs are a shell task in `mise.toml`. The test of such a task is still Python.

## Write a script

Put a script of the project into `scripts/`. A script for one part of the site stands beside that part, as `docs/pictures/make.py` does.

Start a new script with these lines. The block between the two marks is the [inline metadata](https://docs.astral.sh/uv/guides/scripts/) of the script, and `uv` reads it to choose the Python and the packages:

```python
#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""What the script does, and what each exit status means."""
```

- Add a task to `mise.toml` that runs `uv run --script <file>`. People and CI start the task and not the file.
- Put the work into functions, and let `main` return the exit status. Call `main` only under `if __name__ == "__main__":`. A test can then import the script.
- Use the standard library if it can do the work. If the script needs a package, pin its exact version in `dependencies`. Also add the package to the option `with` of pytest in `mise.toml`, because the tests do not read the metadata. Renovate updates PyYAML there. It finds a package by the exact text of the option, so a new package needs a rule in `renovate.json`. After a change of this option, run `mise install --force "pypi:pytest"`, because `mise` does not install pytest again for it.
- If a program fails or gives no usable answer, stop with an error that names the reason. A script that guards something must never pass because an answer is missing.

## Run the tests

| Command | Runs |
|---|---|
| `mise run test:scripts` | The tests in `scripts/` |
| `mise run test:config` | Only `test_config.py` and `test_release_config.py`, which are in `scripts/` too. They start no program |
| `mise run docs:check` | The checks of the site, with the tests in `docs/pictures/` |
| `mise exec -- pytest` | All of these tests |
| `mise exec -- pytest -k <name>` | The tests whose name holds `<name>` |

CI runs `test:scripts` and `docs:check` on each pull request.

`mise.toml` pins Python, `uv` and pytest, and `mise` installs pytest with `uv`. So you install nothing by hand, and Renovate updates each pin. The file `pytest.toml` holds the settings of pytest. If you put tests into a new directory, add it to `testpaths` there. If a test imports a script of that directory, add the directory to `pythonpath` too. Then add it to a task that CI runs.

The scripts of the project skills in `.agents/skills/` are an exception, because their tests still use `unittest`. If you change such a test, keep its form. Do not copy that form into a test of another script. The task `mise run test:audit` runs the tests of the skill `tracking-audit`.

## Write a test

The file `test_<name>.py` stands beside the script `<name>.py`. Two files show the form:

- `scripts/test_rust_check.py` imports the script and calls its functions.
- `docs/pictures/test_make.py` runs a whole task with stand-ins for the programs that it starts.

These rules hold for both:

- A test is a function with a plain `assert`. Its name says what is true, such as `test_each_join_gets_the_link_of_the_host`.
- For one rule with several inputs, use `pytest.mark.parametrize`. Give an input an `id` if its value does not explain itself.
- Put shared preparation into a fixture. If a run is slow and several tests only read its result, give the fixture `scope="module"`, so that it runs one time.
- Use the fixtures of pytest and no code of your own: `tmp_path` for files, `monkeypatch` for variables and functions, and `capsys` for the output.
- A test uses no network, no login and no file of the person who runs it.
- A test does not sleep. It waits for the event that it needs, such as the end of a program.
- If other programs use the exit status of the script, one test runs the script as a program and checks the status. A script that stops with a Python error also ends with the status 1, so check the message too.

### Tests of a workflow, a task or a setting

Such a test compares two files that must agree, or it runs the script of a task and checks what the script does. It can also find a fault that shows nowhere else. Do not write a test that only repeats a line of the file.

The fixtures in `scripts/conftest.py` read the files:

| Fixture | Gives |
|---|---|
| `workflow("ci.yml")` | A workflow as a dictionary. Each value is a text, so `false` is `"false"` |
| `mise` | The content of `mise.toml` as a dictionary |
| `task_script("release:sign")` | The script of a task |
| `stand_ins()` | A new directory with a `bin/` that is first on `PATH`, for the programs that a script calls |

If the test starts no program, add it to `test_config.py`, or to `test_release_config.py` for a release. The hook runs these two files before a commit of a workflow. The test of a script of a task goes into another file, such as `test_release_sign.py`.

### Stand-ins for programs

A stand-in is a small program that takes the place of a real one, such as `gh` or `vhs`. Write it into `tmp_path`, make it executable, and put its directory first on `PATH`. Pass the whole environment of the script in `env`, so that nothing of your shell reaches it:

```python
gh = tmp_path / "gh"
gh.write_text("#!/bin/sh\necho '[]'\n")
gh.chmod(0o755)
script = subprocess.run(
    [sys.executable, rust_check.__file__],
    env={
        "PATH": f"{tmp_path}:/usr/bin:/bin",
        "GITHUB_REPOSITORY": "owner/name",
        "RELEASE_COMMIT": "c0",
    },
    capture_output=True,
    text=True,
)
assert script.returncode == 1
assert "None of the last" in script.stderr
```

For a task of `mise.toml`, the fixture `stand_ins` does this work. Its `tool` writes a stand-in, `run` runs the script, and `calls` gives the arguments of each call.

In another test, to check how the script called a program, let the stand-in write its arguments and its environment to a file as JSON. Then the test reads each value by its name.

### Make sure that the test can fail

Break the script for a moment in the way that the test must find, and run the test. If it still passes, it proves nothing. Then take the edit back.

The part [What the tests cover](/contributing/build/#what-the-tests-cover) says what no test proves, such as the text of a page. It holds for these tests too.
