"""Tests of rubric.py.

Run: uv run --with markdown-it-py python -m unittest discover .agents/skills/brand-compliance
"""

from __future__ import annotations

import hashlib
import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
sys.path.insert(0, str(HERE))

import rubric  # noqa: E402

PAGE = REPO / rubric.PAGE

# A stand-in for the drift and color check. It fails each half that FAIL names.
STUB = """import os, sys
half = sys.argv[sys.argv.index('--only') + 1]
if half in os.environ.get('FAIL', '').split(','):
    print(f'{half}: a problem', file=sys.stderr)
    sys.exit(1)
"""


class Tree:
    """A small git repository: the rubric page, a README and a stub check, in one commit."""

    def __init__(self, fail: str = "") -> None:
        self.dir = Path(tempfile.mkdtemp(prefix="rubric-test-"))
        (self.dir / rubric.PAGE).parent.mkdir(parents=True)
        shutil.copy(PAGE, self.dir / rubric.PAGE)
        (self.dir / "README.md").write_text("# mu-portal\n\nmu-portal is a client.\n")
        stub = self.dir / "stub_check.py"
        stub.write_text(STUB)
        self.check = f"{sys.executable} {stub}"
        self.fail = fail
        self.git("init", "-q")
        self.commit()

    def git(self, *args: str) -> None:
        identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"]
        subprocess.run(["git", *identity, *args], cwd=self.dir, check=True, capture_output=True)

    def commit(self) -> None:
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", "c")

    def page(self, rel: str, text: str) -> None:
        path = self.dir / "docs/src/content/docs" / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def run(self, base: str = "HEAD") -> tuple[int, str, str]:
        out, err = io.StringIO(), io.StringIO()
        check, rubric.CHECK = rubric.CHECK, self.check
        os.environ["FAIL"] = self.fail
        try:
            with redirect_stdout(out), redirect_stderr(err):
                code = rubric.main(["--root", str(self.dir), "--base", base])
        finally:
            rubric.CHECK = check
            del os.environ["FAIL"]
        return code, out.getvalue(), err.getvalue()

    def snapshot(self) -> dict[str, str]:
        return {str(p.relative_to(self.dir)): hashlib.sha256(p.read_bytes()).hexdigest() for p in self.dir.rglob("*") if p.is_file()}


def row(out: str, name: str) -> str:
    return next(line.split()[1] for line in out.splitlines() if line.startswith(f"{name} "))


class Rows(unittest.TestCase):
    def test_all_mechanical_rows_pass(self) -> None:
        code, out, _ = Tree().run()
        self.assertEqual(code, 0)
        self.assertEqual([row(out, r) for r in rubric.KNOWN], ["pass", "pass", "pass", "needs-review", "needs-review"])

    def test_a_failed_row_sets_the_exit_status(self) -> None:
        code, out, _ = Tree(fail="drift").run()
        self.assertEqual(code, 1)
        self.assertEqual((row(out, "exports"), row(out, "colors")), ("fail", "pass"))
        self.assertIn("drift: a problem", out)

    def test_a_stray_color_fails_only_its_row(self) -> None:
        code, out, _ = Tree(fail="colors").run()
        self.assertEqual(code, 1)
        self.assertEqual((row(out, "exports"), row(out, "colors")), ("pass", "fail"))

    def test_a_rubric_table_with_no_known_row_stops_the_script(self) -> None:
        tree = Tree()
        page = tree.dir / rubric.PAGE
        page.write_text("\n".join(ln for ln in page.read_text().splitlines() if not ln.startswith("| `name`")))
        code, _, err = tree.run()
        self.assertEqual(code, 2)
        self.assertIn("lacks the row name", err)

    def test_the_rubric_table_has_each_row(self) -> None:
        rows = dict(rubric.rubric_rows(REPO))
        self.assertEqual(rows, rubric.KNOWN)

    def test_the_script_changes_no_file(self) -> None:
        tree = Tree(fail="drift")
        tree.page("guides/x.md", "# Mu-Portal\n")
        before = tree.snapshot()
        tree.run()
        self.assertEqual(tree.snapshot(), before)


class Judgment(unittest.TestCase):
    def test_each_judgment_row_lists_its_changed_files(self) -> None:
        tree = Tree()
        tree.git("branch", "start")
        tree.page("guides/a b.md", "Text.\n")
        (tree.dir / "crates/x/src").mkdir(parents=True)
        (tree.dir / "crates/x/src/lib.rs").write_text("\n")
        tree.commit()
        code, out, _ = tree.run("start")
        self.assertEqual(code, 0)
        self.assertIn("voice-docs needs-review\n  docs/src/content/docs/guides/a b.md\nvoice-client", out)
        self.assertIn("voice-client needs-review\n  crates/x/src/lib.rs\n", out)

    def test_a_base_that_git_cannot_read_stops_the_script(self) -> None:
        code, out, err = Tree().run("no-such-branch")
        self.assertEqual(code, 2)
        self.assertNotIn("needs-review", out)
        self.assertIn("no-such-branch", err)


class Name(unittest.TestCase):
    def name_row(self, rel: str, text: str) -> tuple[str, str]:
        tree = Tree()
        tree.page(rel, text)
        code, out, _ = tree.run()
        self.assertEqual(code, 1 if row(out, "name") == "fail" else 0)
        return row(out, "name"), out

    def test_a_wrong_spelling_fails_the_row(self) -> None:
        result, out = self.name_row("guides/a.md", "---\ntitle: A\n---\n\nIntro.\n\nMu-Portal is a client.\n")
        self.assertEqual(result, "fail")
        self.assertIn("docs/src/content/docs/guides/a.md:7: 'Mu-Portal'", out)
        code, _, _ = Tree().run()
        self.assertEqual(code, 0)
        tree = Tree()
        tree.page("guides/a.md", "Mu-Portal is a client.\n")
        self.assertEqual(tree.run()[0], 1)

    def test_a_code_span_does_not_count(self) -> None:
        self.assertEqual(self.name_row("guides/a.md", "Set `MU_PORTAL_HOME` first.\n")[0], "pass")
        self.assertEqual(self.name_row("guides/a.md", "Run `Mu-Portal start` first.\n")[0], "pass")

    def test_a_code_block_does_not_count(self) -> None:
        self.assertEqual(self.name_row("guides/a.md", "Run this:\n\n```sh\nMu_Portal start\n```\n")[0], "pass")

    def test_each_separator_form_fails(self) -> None:
        for spelling in ("mu portal", "mu_portal", "MuPortal"):
            with self.subTest(spelling):
                result, out = self.name_row("guides/a.md", f"The {spelling} client.\n")
                self.assertEqual(result, "fail")
                self.assertIn(repr(spelling), out)

    def test_a_name_split_by_a_line_break_fails(self) -> None:
        result, out = self.name_row("guides/a.md", "The client named Mu\nPortal is here.\n")
        self.assertEqual(result, "fail")
        self.assertIn("a.md:1: 'Mu Portal'", out)

    def test_the_readme_and_contributing_are_read(self) -> None:
        for name in ("README.md", "CONTRIBUTING.md"):
            with self.subTest(name):
                tree = Tree()
                (tree.dir / name).write_text("Mu Portal is a client.\n")
                code, out, _ = tree.run()
                self.assertEqual(code, 1)
                self.assertIn(f"{name}:1: 'Mu Portal'", out)

    def test_a_link_target_does_not_count(self) -> None:
        self.assertEqual(self.name_row("guides/a.md", "See [the site](https://example.com/Mu-Portal/).\n")[0], "pass")
        self.assertEqual(self.name_row("guides/a.md", "See <https://example.com/Mu-Portal/>.\n")[0], "pass")

    def test_a_link_target_in_the_front_matter_does_not_count(self) -> None:
        text = "---\ntitle: A\nhero:\n  actions:\n    - text: Start\n      link: /guides/Mu-Portal/\n---\n\nThe mu-portal server.\n"
        self.assertEqual(self.name_row("index.md", text)[0], "pass")

    def test_a_title_in_the_front_matter_counts(self) -> None:
        result, out = self.name_row("guides/a.md", "---\ndescription: A page.\ntitle: Mu-Portal\n---\n\nIntro.\n")
        self.assertEqual(result, "fail")
        self.assertIn("docs/src/content/docs/guides/a.md:3: 'Mu-Portal'", out)

    def test_an_import_line_of_an_mdx_page_does_not_count(self) -> None:
        text = "---\ntitle: A\n---\nimport MuPortal from './x.astro'\n\n<MuPortal />\n\nThe mu-portal server.\n"
        self.assertEqual(self.name_row("architecture/a.mdx", text)[0], "pass")

    def test_prose_in_an_mdx_page_counts(self) -> None:
        self.assertEqual(self.name_row("architecture/a.mdx", "import X from './x.astro'\n\nThe Mu Portal server.\n")[0], "fail")

    def test_indented_prose_in_an_mdx_page_counts(self) -> None:
        text = "import X from './x.astro'\n\n<X>\n\tThe Mu Portal server.\n</X>\n"
        self.assertEqual(self.name_row("architecture/a.mdx", text)[0], "fail")


class RealTree(unittest.TestCase):
    def test_the_real_check_passes_and_changes_nothing(self) -> None:
        status = lambda: subprocess.run(["git", "status", "--porcelain"], cwd=REPO, capture_output=True, text=True).stdout  # noqa: E731
        before = status()
        out = io.StringIO()
        with redirect_stdout(out):
            code = rubric.main(["--root", str(REPO)])
        self.assertEqual(code, 0, out.getvalue())
        self.assertEqual((row(out.getvalue(), "exports"), row(out.getvalue(), "colors")), ("pass", "pass"))
        self.assertEqual(status(), before)


if __name__ == "__main__":
    unittest.main()
