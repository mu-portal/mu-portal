"""Tests of rust_check.py. Run: mise run test:scripts"""

import contextlib
import io
import os
import subprocess
import unittest
from unittest import mock

import rust_check
from rust_check import checked_commit

type Checks = list[tuple[str, str | None]]

REPO = "owner/name"
DECIDED = ("affected", "success")
SKIP = ("rust (${{ matrix.os }})", "skipped")
SKIPPED: Checks = [DECIDED, SKIP]


def rust(macos: str | None) -> Checks:
    """The checks of a commit whose job `rust` passed on Linux."""
    return [DECIDED, ("rust (linux)", "success"), ("rust (macos)", macos)]


PASSED = rust("success")


def github(*commits: Checks) -> mock.Mock:
    """A stand-in for GitHub. The commit c0 has the first checks, its first parent c1 has the
    second ones, and so on. A check with no result still runs."""
    answers: dict[str, object] = {
        f"repos/{REPO}/commits?sha=c0&per_page=100": [
            {"sha": f"c{n}", "parents": [{"sha": f"c{n + 1}"}, {"sha": "side"}]}
            for n in range(len(commits))
        ]
    }
    for n, checks in enumerate(commits):
        path = f"repos/{REPO}/commits/c{n}/check-runs?filter=latest&per_page=100"
        answers[path] = {
            "total_count": len(checks),
            "check_runs": [
                {
                    "name": name,
                    "conclusion": result,
                    "status": "completed" if result else "in_progress",
                }
                for name, result in checks
            ],
        }
    return mock.patch.object(rust_check, "gh", side_effect=answers.__getitem__)


class RustCheck(unittest.TestCase):
    def refuses(self, reason: str) -> None:
        """The script refuses a release of c0, and it prints the reason."""
        env = {"GITHUB_REPOSITORY": REPO, "RELEASE_COMMIT": "c0"}
        errors = io.StringIO()
        with mock.patch.dict(os.environ, env), contextlib.redirect_stderr(errors):
            self.assertEqual(rust_check.main(), 1)
        self.assertIn(reason, errors.getvalue())

    def test_only_text_after_a_checked_commit(self) -> None:
        for commits, checked in [
            ([PASSED], "c0"),
            ([SKIPPED, SKIPPED, PASSED, rust("failure")], "c2"),
        ]:
            with self.subTest(checked), github(*commits):
                self.assertEqual(checked_commit(REPO, "c0"), checked)

    def test_the_last_rust_check_did_not_pass(self) -> None:
        for result in ["failure", "cancelled", "skipped", None]:
            with self.subTest(result), github(SKIPPED, rust(result), PASSED):
                self.refuses("commit c1 did not pass")

    def test_a_commit_with_no_decision(self) -> None:
        for checks in [[], [SKIP], [("affected", "failure"), SKIP], [DECIDED]]:
            with self.subTest(checks), github(SKIPPED, checks, PASSED):
                self.refuses("commit c1 did not pass")

    def test_no_checked_commit(self) -> None:
        with github(SKIPPED, SKIPPED):
            self.refuses("None of the last")

    def test_no_answer(self) -> None:
        for status, text, reason in [
            (1, "[]", "GitHub did not answer"),
            (0, "", "GitHub gave no JSON"),
            (0, "[]", "None of the last"),
        ]:
            answer = subprocess.CompletedProcess([], status, text, "no route")
            with (
                self.subTest(status=status, text=text),
                mock.patch.object(subprocess, "run", return_value=answer),
            ):
                self.refuses(reason)


if __name__ == "__main__":
    unittest.main()
