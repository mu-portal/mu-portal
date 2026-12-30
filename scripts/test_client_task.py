"""Test of the shell task `client`, with a stand-in for `target/local/mu`.

Run: mise run test:scripts. No test builds or starts `mu`.
"""

from collections.abc import Callable
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from conftest import StandIns


def test_client_task_warns_about_an_older_server(
    stand_ins: Callable[[], StandIns], mise: dict[str, Any]
) -> None:
    tools = stand_ins()
    status = r"printf 'running\nbuild:   different\n'"
    tools.tool("target/local/mu", f'[ "$1 $2" != "server status" ] || {status}')
    # mise runs the commands of the list in order.
    answers = [tools.run(command) for command in mise["tasks"]["client"]["run"]]
    assert [answer.returncode for answer in answers] == [0, 0], answers
    assert "target/local/mu server restart" in answers[0].stderr
    assert tools.calls("mu") == [["server", "status"], ["client"]]
