"""Tests of the caches of the job rust in the workflow of CI. Run: mise run test:scripts"""

import json
import subprocess
from pathlib import Path

WORKFLOW = Path(__file__).parent.parent / ".github/workflows/ci.yml"
WITH_VOLUME = "steps.cache.outputs.kind == 'namespace'"
WITHOUT_VOLUME = "steps.cache.outputs.kind != 'namespace'"


def test_a_job_with_a_volume_uses_no_cache_of_github() -> None:
    read = subprocess.run(
        ["yq", "--output-format=json", ".jobs.rust.steps", str(WORKFLOW)],
        capture_output=True,
        text=True,
        check=True,
    )
    steps = json.loads(read.stdout)
    actions = [step.get("uses", "").split("@")[0] for step in steps]
    by_action = dict(zip(actions, steps, strict=True))
    volume = by_action["namespacelabs/nscloud-cache-action"]
    tools = by_action["jdx/mise-action"]

    assert actions[0] == "actions/github-script"
    assert steps[0]["id"] == "cache"
    assert volume["if"] == WITH_VOLUME
    assert steps.index(volume) < steps.index(tools)
    assert tools["with"]["cache"] == "${{ %s }}" % WITHOUT_VOLUME
    assert by_action["Swatinem/rust-cache"]["if"] == WITHOUT_VOLUME
