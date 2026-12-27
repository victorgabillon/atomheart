"""Run the owned language-independent rules fixture through actual Python dynamics."""

import json
from pathlib import Path

from atomheart.games.integer_reduction import (
    IntegerReductionDynamics,
    IntegerReductionState,
)


def test_bilingual_integer_fixture() -> None:
    """Preserve ordered actions, immutable successors and winner-free terminality."""
    fixture = (
        Path(__file__).resolve().parents[3] / "specs/fixtures/integer-reduction-v1.json"
    )
    # tests/games/integer_reduction is three directories below the repository root.
    rules = IntegerReductionDynamics()
    for case in json.loads(fixture.read_text())["cases"]:
        state = IntegerReductionState(int(case["state"]))
        assert state.tag == state.value
        assert state.is_game_over() == case["terminal"]
        actual = []
        for action in rules.legal_actions(state).get_all():
            transition = rules.step(state, action)
            actual.append([action, str(transition.next_state.value)])
            if transition.is_over:
                assert transition.over_event is not None
                assert transition.over_event.is_success()
                assert transition.over_event.winner is None
        assert actual == case["transitions"]
        assert str(state.value) == case["state"]
