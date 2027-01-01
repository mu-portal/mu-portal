"""Write one small mise.toml for each group of tools.

mise.toml holds the tools and the tasks, so an edit of a task would install each tool again. The
file of a group holds only the pins that the group needs, so its tasks keep their cache key.
"""

import json
import shutil
import tomllib
from pathlib import Path

GROUPS = {
    "rust": ["cargo-deny", "github:nextest-rs/nextest", "protoc"],
    "docs": ["node", "pnpm", "python", "uv", "pypi:pytest"],
    "lint": [
        "actionlint", "changie", "hk", "node", "npm:@fission-ai/openspec", "taplo", "yq", "zizmor",
    ],
    "scripts": [
        "cargo-dist", "changie", "cosign", "hk", "node", "python", "uv", "pypi:pytest", "yq",
        "github:EmbarkStudios/cargo-about", "github:CycloneDX/cyclonedx-rust-cargo", "zig",
    ],
}


def value(pin: object) -> str:
    if isinstance(pin, dict):
        return "{ " + ", ".join(f"{key} = {value(each)}" for key, each in pin.items()) + " }"
    return json.dumps(pin)


config = tomllib.loads(Path("mise.toml").read_text())
for group, names in GROUPS.items():
    folder = Path(".pins") / group
    folder.mkdir(parents=True, exist_ok=True)
    lines = ["[settings]", *(f"{key} = {value(each)}" for key, each in config["settings"].items())]
    # A name that mise.toml no longer holds stops the run here.
    lines += ["", "[tools]", *(f"{json.dumps(name)} = {value(config['tools'][name])}" for name in names)]
    (folder / "mise.toml").write_text("\n".join(lines) + "\n")
shutil.copy("rust-toolchain.toml", ".pins/rust/rust-toolchain.toml")
shutil.copy("rust-toolchain.toml", ".pins/scripts/rust-toolchain.toml")
