#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Read each issue of the repository from GitHub into one JSON file.

The read is one GraphQL call for each page, one call at a time. After each call the
script reads the `x-ratelimit-remaining` header, and it stops before fewer than
`--reserve` calls are left. It changes nothing on GitHub.

Exit status: 0 the file is written, 1 the reserve stopped the read or a call failed.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

QUERY = """
query($owner: String!, $name: String!, $cursor: String, $size: Int!) {
  repository(owner: $owner, name: $name) {
    issues(first: $size, after: $cursor, orderBy: {field: CREATED_AT, direction: ASC}) {
      pageInfo { hasNextPage endCursor }
      nodes {
        number title body state stateReason createdAt updatedAt closedAt url
        author { login }
        assignees(first: 10) { nodes { login } }
        labels(first: 20) { nodes { name } }
        milestone { number title description state closedAt }
        issueType { name }
        parent { number }
        subIssues(first: 100) { totalCount nodes { number } }
        blockedBy(first: 50) { totalCount nodes { number } }
        closedByPullRequestsReferences(first: 10, includeClosedPrs: true) {
          nodes { number merged }
        }
        comments(first: 50) { totalCount nodes { author { login } createdAt body } }
        projectItems(first: 5) {
          nodes {
            project { number }
            status: fieldValueByName(name: "Status") {
              ... on ProjectV2ItemFieldSingleSelectValue { name }
            }
            priority: fieldValueByName(name: "Priority") {
              ... on ProjectV2ItemFieldSingleSelectValue { name }
            }
          }
        }
      }
    }
  }
}
"""


def call(owner: str, name: str, cursor: str | None, size: int) -> tuple[dict, int]:
    """One GraphQL call. Returns the data and the calls that are left."""
    args = ["gh", "api", "-i", "graphql", "-f", f"query={QUERY}"]
    args += ["-F", f"owner={owner}", "-F", f"name={name}", "-F", f"size={size}"]
    if cursor:
        args += ["-f", f"cursor={cursor}"]
    out = subprocess.run(args, check=True, capture_output=True, text=True).stdout
    head, _, body = out.replace("\r\n", "\n").partition("\n\n")
    headers = {
        key.strip().lower(): value.strip()
        for key, _, value in (line.partition(":") for line in head.splitlines()[1:])
    }
    remaining = headers.get("x-ratelimit-remaining")
    if remaining is None:
        raise SystemExit("the answer has no x-ratelimit-remaining header")
    data = json.loads(body)
    if "errors" in data:
        raise SystemExit(f"GraphQL errors: {data['errors']}")
    return data["data"]["repository"]["issues"], int(remaining)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default="mu-portal/mu-portal")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--size", type=int, default=50)
    parser.add_argument("--reserve", type=int, default=1000)
    args = parser.parse_args()
    owner, name = args.repo.split("/")

    issues: list[dict] = []
    cursor: str | None = None
    calls = 0
    while True:
        page, remaining = call(owner, name, cursor, args.size)
        calls += 1
        issues.extend(page["nodes"])
        print(f"call {calls}: {len(issues)} issues, {remaining} calls left", file=sys.stderr)
        if not page["pageInfo"]["hasNextPage"]:
            break
        if remaining <= args.reserve:
            print(f"stop: only {remaining} calls are left", file=sys.stderr)
            return 1
        cursor = page["pageInfo"]["endCursor"]

    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps({"repo": args.repo, "issues": issues}, indent=1))
    print(f"{len(issues)} issues in {calls} calls -> {args.out}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
