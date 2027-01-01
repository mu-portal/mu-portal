"""Split the built test programs into one shard for each crate, and a few for a large crate.

Each shard gets the list of its programs in the form of nextest, and a task in .shards/tasks.json
that names the files it reads. RWX keys a task on the content of these files. So a shard runs again
only if one of its programs, or the data that they read, has other bytes.
"""

import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path.cwd()
OUT = Path(".shards")
OUT.mkdir(exist_ok=True)


def run(*command: str) -> str:
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True).stdout


def nextest_list(*options: str) -> dict:
    return json.loads(run("cargo", "nextest", "list", "--locked", "--message-format", "json", *options))


class Build:
    """The test programs of one build, with the number of tests in each."""

    def __init__(self, *options: str) -> None:
        listing = nextest_list("--list-type", "binaries-only", *options)
        self.meta, self.programs = listing["rust-build-meta"], listing["rust-binaries"]
        suites = nextest_list(*options)["rust-suites"]
        self.tests = {name: len(suite["testcases"]) for name, suite in suites.items()}

    def of_crate(self, crate: str) -> dict:
        # nextest fails a run of no tests, so a program without a test is in no shard.
        return {name: each for name, each in self.programs.items() if name.split("::")[0] == crate and self.tests[name]}


def task(key: str, crate: str, build: Build, own: dict, data: list[str], setup: str = "", reads: str = "") -> dict:
    """The task of one shard. `setup` is a command before the tests, and `reads` the file it reads."""
    extra = {}
    if crate == "mu-cli":
        extra = {name: each for name, each in build.meta["non-test-binaries"].items() if "mu-cli" in name}
    meta = {**build.meta, "non-test-binaries": extra, "build-script-out-dirs": {}, "linked-paths": []}
    if "build-script-info" in meta:
        meta["build-script-info"] = {}
    shard = OUT / f"{key}.json"
    shard.write_text(json.dumps({"rust-build-meta": meta, "rust-binaries": own}, sort_keys=True))
    files = [str(Path(each["binary-path"]).relative_to(ROOT)) for each in own.values()]
    files += [reads] if reads else [f"target/{each['path']}" for group in extra.values() for each in group]
    size = sum(Path(each).stat().st_size for each in files)
    print(f"{key}: {sum(build.tests[name] for name in own)} tests, {len(own)} programs, {size / 1e6:.0f} MB")
    return {
        "key": key,
        "use": ["setup.rust", "setup.build-tests"],
        # The tests wait more than they compute, so two of them share a processor.
        "runner": {"cpus": 4},
        # Without it, insta asks cargo for the root, and cargo wants the sources.
        "env": {"INSTA_WORKSPACE_ROOT": str(ROOT)},
        "run": setup
        + "cargo-nextest nextest run --test-threads 8 --profile rwx --tool-config-file rwx:$PWD/.rwx/nextest.toml"
        + f" --binaries-metadata .shards/{key}.json --cargo-metadata .shards/cargo-metadata.json",
        "filter": [*sorted(files), str(shard), ".shards/cargo-metadata.json", ".config/nextest.toml",
                   ".rwx/nextest.toml", "Cargo.toml", "Cargo.lock", *data],
        "outputs": {
            "filesystem": False,
            "test-results": [{"path": "target/nextest/rwx/junit.xml", "options": {"language": "Rust", "framework": "nextest"}}],
        },
    }


# These programs read the source tree or mise.toml, so a change of a source runs them again.
TREE = {"mu-cli::build_task", "mu-cli::journal_backup", "mu-cli::source_rules", "mu-cli::workspace_boundary"}
TREE_DATA = ["crates", "mise.toml", ".cargo", "rust-toolchain.toml"]
PARTS = {"mu-cli": 4}


def data_of(crate: str) -> list[str]:
    tests = f"crates/{crate}/tests"
    return [f"crates/{crate}/Cargo.toml", tests, f"!{tests}/**/*.rs", "crates/mu-server/tests/support/fake_op.py"]


def split(build: Build, own: dict, parts: int) -> list[dict]:
    """Put each program, the largest first, in the part with the fewest tests."""
    groups: list[dict] = [{} for _ in range(parts)]
    for name in sorted(own, key=lambda name: (-build.tests[name], name)):
        min(groups, key=lambda group: sum(build.tests[each] for each in group))[name] = own[name]
    return groups


def tasks_of(crate: str, build: Build, suffix: str = "", **options: str) -> list[dict]:
    own = build.of_crate(crate)
    tree = {name: each for name, each in own.items() if name in TREE}
    groups = split(build, {name: each for name, each in own.items() if name not in TREE}, PARTS.get(crate, 1))
    tasks = [
        task(f"{crate}{suffix}" + (f"--{part}" if len(groups) > 1 else ""), crate, build, group, data_of(crate), **options)
        for part, group in enumerate(groups, 1)
        if group
    ]
    if tree:
        tasks.append(task(f"{crate}{suffix}--tree", crate, build, tree, TREE_DATA, **options))
    return tasks


(OUT / "cargo-metadata.json").write_text(run("cargo", "metadata", "--format-version", "1", "--locked"))

# The tests of mu-cli run twice, the second time with a delay before each connect to a game. Both
# builds write target/debug/mu, so the one with the delay moves aside and comes back in its shards.
slow = Build("--features", "mu-server/slow-connect", "--workspace", "-E", "package(=mu-cli)")
SLOW_MU = "target/slow-connect/mu"
Path(SLOW_MU).parent.mkdir(exist_ok=True)
shutil.copy2("target/debug/mu", SLOW_MU)
plain = Build("--workspace")

tasks = tasks_of("mu-cli", slow, "--slow-connect", setup=f"mkdir -p target/debug && cp {SLOW_MU} target/debug/mu && ", reads=SLOW_MU)
for crate in sorted({name.split("::")[0] for name in plain.programs}):
    tasks += tasks_of(crate, plain)
print(f"{sum(plain.tests.values())} tests, and {sum(slow.tests.values())} with a slow connect, in {len(tasks)} shards")
# JSON is YAML too.
(OUT / "tasks.json").write_text(json.dumps(tasks, indent=1))
