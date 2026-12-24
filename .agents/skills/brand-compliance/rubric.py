#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["markdown-it-py>=3"]
# ///
"""Run the brand rubric of mu-portal on a branch.

The rubric is the table under "The rubric" on the page
docs/src/content/docs/contributing/brand.md. The script runs each mechanical
row on the working tree and prints `<row> pass` or `<row> fail`. For a judgment
row it prints `<row> needs-review` and the covered files that commits of the
branch changed. It changes no file. Exit status 1 means that a row failed. Exit
status 2 means that the rubric table lacks a known row, or that git cannot
compare the branch with its base.
"""

from __future__ import annotations

import argparse
import os
import re
import shlex
import subprocess
import sys
from pathlib import Path

from markdown_it import MarkdownIt

PAGE = Path("docs/src/content/docs/contributing/brand.md")
KNOWN = {
    "exports": "mechanical",
    "colors": "mechanical",
    "name": "mechanical",
    "voice-docs": "judgment",
    "voice-client": "judgment",
}
# The command of the drift and color check. MU_BRAND_CHECK replaces it.
CHECK = os.environ.get("MU_BRAND_CHECK", "node docs/brand/check.mjs")
NAME = re.compile(r"\bmu[-_ \n]?portal\b", re.IGNORECASE)
MDX_SKIP = re.compile(r"^\s*(?:import|export)\s|^\s*</?[A-Za-z][\w.]*(?:\s[^>]*)?/?>\s*$")
# The front matter keys whose values are prose. Every other key, such as a link, does not count.
FRONT_PROSE = re.compile(r"^\s*(?:-\s+)?(?:title|description|tagline|text|alt|label)\s*:\s*(.*)$")


def rubric_rows(root: Path) -> list[tuple[str, str]]:
    """The (id, kind) of each row of the rubric table on the page."""
    text = (root / PAGE).read_text()
    section = text.split("## The rubric", 1)[1] if "## The rubric" in text else ""
    rows = []
    for line in section.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")] if line.startswith("|") else []
        if len(cells) >= 2 and (m := re.fullmatch(r"`([a-z-]+)`", cells[0])):
            rows.append((m.group(1), cells[1]))
    return rows


def run_check(root: Path, half: str) -> tuple[bool, list[str]]:
    proc = subprocess.run([*shlex.split(CHECK), "--only", half], cwd=root, capture_output=True, text=True)
    lines = [ln.strip() for ln in (proc.stdout + proc.stderr).splitlines() if ln.strip()]
    return proc.returncode == 0, ([] if proc.returncode == 0 else lines)


def name_files(root: Path) -> list[Path]:
    docs = root / "docs/src/content/docs"
    files = sorted(p for p in docs.rglob("*") if p.suffix in {".md", ".mdx"})
    return files + [root / f for f in ("README.md", "CONTRIBUTING.md") if (root / f).exists()]


def front_matter_prose(lines: list[str]) -> list[str]:
    """The lines with the front matter replaced: a prose value stays on its line, every other line is blank."""
    if not lines or lines[0].strip() != "---":
        return lines
    end = next((i for i in range(1, len(lines)) if lines[i].strip() == "---"), None)
    if end is None:
        return lines
    values = [(m.group(1).strip().strip("'\"") if (m := FRONT_PROSE.match(ln)) else "") for ln in lines[1:end]]
    return ["", *values, "", *lines[end + 1 :]]


def prose_lines(text: str, mdx: bool) -> list[tuple[int, str]]:
    """The (line number, text) of each piece of prose: no code, no link target, no HTML."""
    lines = front_matter_prose(text.split("\n"))
    if mdx:
        lines = ["" if MDX_SKIP.search(ln) else ln for ln in lines]
    md = MarkdownIt("commonmark").enable("table")
    if mdx:
        # MDX has no indented code block: indented text inside a component is prose.
        md.disable("code")
    out = []
    for tok in md.parse("\n".join(lines)):
        if tok.type != "inline" or not tok.map:
            continue
        start = tok.map[0]
        # A paragraph is read as one text, so a name that a line break splits is still seen.
        text, autolink = "", False
        for child in tok.children or []:
            if child.type in ("link_open", "link_close"):
                autolink = child.type == "link_open" and child.markup == "autolink"
            elif child.type in ("softbreak", "hardbreak"):
                text += "\n"
            elif child.type == "text" and not autolink:
                text += child.content
            elif child.type in ("code_inline", "html_inline", "image", "text"):
                text += "\0"
        if text.strip("\0 "):
            out.append((start + 1, text))
    return out


def misspellings(root: Path) -> list[str]:
    found = []
    for path in name_files(root):
        for number, text in prose_lines(path.read_text(), path.suffix == ".mdx"):
            for m in NAME.finditer(text):
                if m.group(0) != "mu-portal":
                    line = number + text.count("\n", 0, m.start())
                    spelling = m.group(0).replace("\n", " ")
                    found.append(f"{path.relative_to(root)}:{line}: {spelling!r}, write mu-portal")
    return found


def changed_files(root: Path, base: str) -> list[str] | None:
    """The files that the branch changed against base, or None when git cannot compare them."""
    proc = subprocess.run(["git", "diff", "--name-only", "-z", f"{base}...HEAD"], cwd=root, capture_output=True, text=True)
    if proc.returncode != 0:
        print(f"rubric: git cannot compare with {base}: {proc.stderr.strip()}", file=sys.stderr)
        return None
    return [p for p in proc.stdout.split("\0") if p]


def covers(row: str, path: str) -> bool:
    if row == "voice-docs":
        return (path.startswith("docs/src/content/docs/") and path.endswith((".md", ".mdx"))) or path in {"README.md", "CONTRIBUTING.md"}
    return path.startswith("crates/") and path.endswith(".rs")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[3], help="the root of the repository")
    parser.add_argument("--base", default="main", help="the branch that the judgment rows compare with")
    args = parser.parse_args(argv)
    root = args.root.resolve()

    rows = rubric_rows(root)
    ids = {r for r, _ in rows}
    missing = [r for r in KNOWN if r not in ids]
    if missing:
        print(f"rubric: {PAGE} lacks the row {', '.join(missing)}", file=sys.stderr)
        return 2

    changed = changed_files(root, args.base)
    if changed is None:
        return 2
    failed = False
    for row, kind in rows:
        if row not in KNOWN:
            print(f"{row} needs-review (unknown row)")
            continue
        if KNOWN[row] == "judgment":
            files = [p for p in changed if covers(row, p)]
            print(f"{row} needs-review")
            for p in files or ["no changed file"]:
                print(f"  {p}")
            continue
        if row in ("exports", "colors"):
            ok, details = run_check(root, "drift" if row == "exports" else "colors")
        else:
            details = misspellings(root)
            ok = not details
        print(f"{row} {'pass' if ok else 'fail'}")
        for d in details:
            print(f"  {d}")
        failed |= not ok
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
