"""One rule fixture shared with the independent native Nim implementation."""

import json
from pathlib import Path

from valanga import Color

from atomheart.games.nim import NimDynamics, NimState


def test_shared_nim_rules() -> None:
    """Side to move belongs to identity, and taking the last stone wins."""
    fixture = json.loads(
        (Path(__file__).resolve().parents[3] / "specs/fixtures/nim-v1.json").read_text()
    )
    dynamics = NimDynamics()
    for case in fixture["cases"]:
        stones = int(case["stones"])
        turn = Color.WHITE if case["turn"] == "white" else Color.BLACK
        other = Color.BLACK if turn == Color.WHITE else Color.WHITE
        state = NimState(stones, turn)
        assert state.tag != NimState(stones, other).tag
        actions = dynamics.legal_actions(state).get_all()
        assert list(actions) == case["actions"]
        for action in actions:
            transition = dynamics.step(state, action)
            assert transition.next_state.tag == (stones - action, other)
            if transition.is_over:
                assert transition.over_event is not None
                assert transition.over_event.winner == turn
        assert state == NimState(stones, turn)
        assert state.is_game_over() == (stones == 0)
