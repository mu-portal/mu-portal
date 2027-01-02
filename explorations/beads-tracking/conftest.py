"""The tests of this folder import its scripts by name. pytest.toml does not list the folder."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
