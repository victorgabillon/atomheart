"""Validated successor replay preserves rules and canonical checkpoint bytes."""

import json
from dataclasses import replace

import pytest

from atomheart.games.morpion import (
    MorpionDynamics,
    MorpionState,
    MorpionStateCheckpointCodec,
    Variant,
    initial_state,
)
from atomheart.games.morpion.dynamics import Action


@pytest.mark.parametrize("variant", list(Variant))
def test_successors_through_last_move(variant: Variant) -> None:
    """Both paths agree through a real game's last move, including metadata."""
    dynamics = MorpionDynamics()
    codec = MorpionStateCheckpointCodec()
    state = initial_state(variant)
    for _ in range(40):
        actions = dynamics.all_legal_actions(state)
        assert actions
        action = actions[0]
        before = (state.points, state.played_moves, dict(state.dir_usage))
        successor = dynamics.next_state(state, action)
        transition = dynamics.step(state, action)
        assert transition.next_state == successor
        assert (state.points, state.played_moves, dict(state.dir_usage)) == before
        assert successor.moves == state.moves + 1
        assert successor.points > state.points
        assert transition.modifications is None
        assert transition.over_event is None
        assert transition.info == {"action": dynamics.action_name(state, action)}
        assert transition.is_over == dynamics.is_terminal_state(successor)
        anchor = codec.dump_anchor_ref(successor)
        restored = codec.load_anchor_ref(anchor)
        assert restored == successor
        assert codec.dump_anchor_ref(restored) == anchor
        delta = codec.dump_delta_from_parent(
            parent_state=state, child_state=successor, branch_from_parent=action
        )
        assert (
            codec.load_child_from_delta(
                parent_state=state, delta_ref=delta, branch_from_parent=action
            )
            == successor
        )
        assert codec.dump_state_summary(restored).is_terminal == transition.is_over
        if transition.is_over:
            assert not dynamics.all_legal_actions(restored)
            return
        state = successor
    pytest.fail("The deterministic game must reach its last move within 40 moves")


@pytest.mark.parametrize("variant", list(Variant))
def test_codec_replay_does_not_search_successors(
    variant: Variant, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Anchors, deltas and round trips must never enumerate the next move."""
    dynamics = MorpionDynamics()
    codec = MorpionStateCheckpointCodec()
    root = initial_state(variant)
    first = (0, -3, 4, 0)
    second = (0, -3, -5, 0)
    parent = dynamics.step(root, first).next_state
    child = dynamics.step(parent, second).next_state

    def forbidden(*_args: object, **_kwargs: object) -> None:
        pytest.fail("Checkpoint replay searched for a successor")

    with monkeypatch.context() as replay:
        replay.setattr(MorpionDynamics, "_enumerate_raw_actions", forbidden)
        # Sorted canonical replay reverses these independent played moves.
        anchor = codec.dump_anchor_ref(child)
        assert json.dumps(anchor, separators=(",", ":")).encode() == (
            b"["
            + (b"0" if variant == Variant.TOUCHING_5T else b"1")
            + b",[9222668330085744635,9222668368740450308]]"
        )
        restored = codec.load_anchor_ref(anchor)
        assert restored == child
        assert codec.dump_anchor_ref(restored) == anchor
        assert codec.load_state_ref(codec.dump_state_ref(child)) == child
        delta = codec.dump_delta_from_parent(
            parent_state=parent, child_state=child, branch_from_parent=second
        )
        assert json.dumps(delta).encode() == b"9222668330085744635"
        assert (
            codec.load_child_from_delta(
                parent_state=parent, delta_ref=delta, branch_from_parent=second
            )
            == child
        )
    # Actual users of terminality still perform the exact check.
    assert codec.dump_state_summary(child).is_terminal == dynamics.is_terminal_state(
        child
    )


@pytest.mark.parametrize("variant", list(Variant))
@pytest.mark.parametrize("action", [(4, 0, 0, 0), (0, -3, 4, 1), (0, 100, 100, 0)])
def test_successor_rejects_illegal_moves(variant: Variant, action: Action) -> None:
    """Both APIs reject range, occupied-point and missing-point violations."""
    dynamics = MorpionDynamics()
    state = initial_state(variant)
    with pytest.raises(ValueError) as direct:
        dynamics.next_state(state, action)
    with pytest.raises(type(direct.value), match=str(direct.value)):
        dynamics.step(state, action)


@pytest.mark.parametrize("variant", list(Variant))
def test_codec_keeps_reconstructed_state_and_invalid_data_checks(
    variant: Variant,
) -> None:
    """An otherwise legal move history must not admit inconsistent geometry."""
    dynamics = MorpionDynamics()
    codec = MorpionStateCheckpointCodec()
    parent = initial_state(variant)
    action = (0, -3, 4, 0)
    child = dynamics.next_state(parent, action)
    wrong = replace(child, points=child.points | {(100, 100)})
    with pytest.raises(ValueError):
        codec.dump_anchor_ref(wrong)
    with pytest.raises(ValueError):
        codec.dump_delta_from_parent(parent_state=parent, child_state=wrong)
    code = codec.dump_delta_from_parent(parent_state=parent, child_state=child)
    with pytest.raises(ValueError):
        codec.load_child_from_delta(parent_state=child, delta_ref=code)
    with pytest.raises(ValueError):
        codec.load_child_from_delta(
            parent_state=parent, delta_ref=code, branch_from_parent=(0, -3, -5, 0)
        )
    for invalid in [True, -1, 1 << 64, [code]]:
        with pytest.raises((ValueError, TypeError)):
            codec.load_child_from_delta(parent_state=parent, delta_ref=invalid)
    with pytest.raises(ValueError):
        codec.load_anchor_ref(
            (0 if variant == Variant.TOUCHING_5T else 1, (code, code))
        )


@pytest.mark.parametrize("variant", list(Variant))
def test_successor_keeps_overlap_and_parallel_rules(variant: Variant) -> None:
    """Omitting terminal discovery must not omit segment or variant legality."""
    dynamics = MorpionDynamics()
    state = MorpionState(
        points=frozenset((x, 0) for x in range(8)),
        used_unit_segments=frozenset(((x, 0), (x + 1, 0)) for x in range(4)),
        dir_usage={((x, 0), 0): 1 if x in (0, 4) else 2 for x in range(5)},
        played_moves=frozenset({(0, 0, 4, 0)}),
        moves=1,
        variant=variant,
    )
    for operation in (dynamics.step, dynamics.next_state):
        with pytest.raises(ValueError, match="overlaps existing segment"):
            operation(state, (0, -1, 0, 0))
    if variant == Variant.DISJOINT_5D:
        with pytest.raises(ValueError, match="5T/5D"):
            dynamics.next_state(state, (0, 4, 0, 4))
    else:
        assert (
            dynamics.next_state(state, (0, 4, 0, 4))
            == dynamics.step(state, (0, 4, 0, 4)).next_state
        )
